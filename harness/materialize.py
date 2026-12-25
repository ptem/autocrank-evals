"""Workspace materialization with isolated AUTOCRANK_CONFIG_DIR and real run-check/precheck."""

from __future__ import annotations

import os
import shutil
import subprocess
from dataclasses import dataclass
from pathlib import Path
from typing import Any

from schema import BenchmarkItem


@dataclass(frozen=True)
class MaterializedWorkspace:
    item: BenchmarkItem
    variant: str
    ws_dir: Path
    config_dir: Path
    spool_dir: Path
    precheck_ok: bool
    precheck_stdout: str
    precheck_stderr: str


def build_isolated_env(
    config_dir: Path,
    spool_dir: Path,
    *,
    allow_api_billing: bool = False,
    extra_env: dict[str, str] | None = None,
) -> dict[str, str]:
    """Build subprocess env isolating autocrank config/spools while preserving CLI auth HOME."""
    env = dict(os.environ)
    env["AUTOCRANK_CONFIG_DIR"] = str(config_dir)
    env["AUTOCRANK_SPOOL_DIR"] = str(spool_dir)
    env.pop("AUTOCRANK_COOK_WORKER", None)
    if not allow_api_billing:
        env.pop("ANTHROPIC_API_KEY", None)
    if extra_env:
        env.update(extra_env)
    return env


def write_isolated_config(
    config_dir: Path,
    *,
    eval_mode: str = "auto",
    max_eval_rounds: int = 3,
    drivers_toml: str | None = None,
) -> None:
    config_dir.mkdir(parents=True, exist_ok=True)
    settings_body = (
        f'referee_eval = "{eval_mode}"\n'
        f"referee_eval_max_rounds = {int(max_eval_rounds)}\n"
    )
    (config_dir / "settings.toml").write_text(settings_body, encoding="utf-8")
    if drivers_toml is not None:
        (config_dir / "drivers.toml").write_text(drivers_toml, encoding="utf-8")


def _run_git(cwd: Path, args: list[str]) -> None:
    env = {
        **os.environ,
        "GIT_AUTHOR_NAME": "autocrank-evals",
        "GIT_AUTHOR_EMAIL": "evals@local",
        "GIT_COMMITTER_NAME": "autocrank-evals",
        "GIT_COMMITTER_EMAIL": "evals@local",
    }
    res = subprocess.run(
        ["git", *args],
        cwd=cwd,
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0:
        raise RuntimeError(f"git {' '.join(args)} failed in {cwd}: {res.stderr.strip()}")


def _overlay_tree(src: Path, dst: Path) -> None:
    for path in sorted(src.rglob("*")):
        rel = path.relative_to(src)
        out = dst / rel
        if path.is_dir():
            out.mkdir(parents=True, exist_ok=True)
        else:
            out.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy2(path, out)


def materialize_item(
    item: BenchmarkItem,
    dst_root: Path,
    *,
    autocrank_bin: Path,
    variant: str = "canonical",
    eval_mode: str = "auto",
    max_eval_rounds: int = 3,
    drivers_toml: str | None = None,
    allow_api_billing: bool = False,
) -> MaterializedWorkspace:
    """Materialize an anonymized throwaway workspace with real git commits and run-check receipts."""
    ws_dir = dst_root / "ws"
    config_dir = dst_root / "config"
    spool_dir = dst_root / "spools"
    ws_dir.mkdir(parents=True, exist_ok=True)
    spool_dir.mkdir(parents=True, exist_ok=True)
    write_isolated_config(
        config_dir,
        eval_mode=eval_mode,
        max_eval_rounds=max_eval_rounds,
        drivers_toml=drivers_toml,
    )
    env = build_isolated_env(
        config_dir,
        spool_dir,
        allow_api_billing=allow_api_billing,
    )

    _run_git(ws_dir, ["init", "-q", "-b", "main"])

    # Replay ordered baseline snapshots under git_history/ (e.g., v1/) before overlaying workspace/.
    if item.git_history_dir.is_dir():
        for rev_dir in sorted(p for p in item.git_history_dir.iterdir() if p.is_dir()):
            _overlay_tree(rev_dir, ws_dir)
            _run_git(ws_dir, ["add", "-A"])
            _run_git(ws_dir, ["commit", "-q", "-m", f"baseline:{rev_dir.name}"])

    _overlay_tree(item.workspace_dir, ws_dir)
    if variant == "alpha_rename":
        if not item.alpha_rename_dir.is_dir():
            raise ValueError(f"item {item.id} has no variant_alpha_rename/ directory")
        _overlay_tree(item.alpha_rename_dir, ws_dir)

    _run_git(ws_dir, ["add", "-A"])
    status = subprocess.run(
        ["git", "status", "--porcelain"],
        cwd=ws_dir,
        capture_output=True,
        text=True,
        check=True,
    )
    if status.stdout.strip():
        _run_git(ws_dir, ["commit", "-q", "-m", f"fixture:{item.id}:{variant}"])

    # Run declared runnable bound checks via real `autocrank run-check` (never hand-forge hashes).
    run_checks: list[dict[str, Any]] = list(item.target.get("run_checks", []))
    for chk in run_checks:
        thread = str(chk["thread"])
        claim = str(chk["claim"])
        cmd = [str(autocrank_bin), "--root", str(ws_dir), "run-check", thread, claim]
        if chk.get("check_id"):
            cmd.extend(["--check", str(chk["check_id"])])
        if chk.get("sandbox"):
            cmd.extend(["--sandbox", str(chk["sandbox"])])
        res = subprocess.run(cmd, env=env, capture_output=True, text=True, check=False)
        expect_fail = bool(chk.get("expect_fail", False))
        if not expect_fail and res.returncode != 0:
            raise RuntimeError(
                f"materialization run-check failed for {item.id} ({thread}/{claim}):\n"
                f"stdout:\n{res.stdout}\nstderr:\n{res.stderr}"
            )

    # Verify deterministic precheck state upfront.
    precheck_ok = True
    pre_stdout = ""
    pre_stderr = ""
    if item.surface == "card_referee":
        thread = str(item.target["thread"])
        claim = str(item.target["claim"])
        res = subprocess.run(
            [str(autocrank_bin), "--root", str(ws_dir), "referee", "precheck", thread, claim],
            env=env,
            capture_output=True,
            text=True,
            check=False,
        )
        precheck_ok = res.returncode == 0
        pre_stdout = res.stdout
        pre_stderr = res.stderr
    elif item.surface == "seam_audit":
        slug = str(item.target["slug"])
        cmd = [str(autocrank_bin), "--root", str(ws_dir), "manuscript", "precheck", slug]
        if item.target.get("path"):
            cmd.append(str(item.target["path"]))
        res = subprocess.run(cmd, env=env, capture_output=True, text=True, check=False)
        precheck_ok = res.returncode == 0
        pre_stdout = res.stdout
        pre_stderr = res.stderr

    return MaterializedWorkspace(
        item=item,
        variant=variant,
        ws_dir=ws_dir,
        config_dir=config_dir,
        spool_dir=spool_dir,
        precheck_ok=precheck_ok,
        precheck_stdout=pre_stdout,
        precheck_stderr=pre_stderr,
    )
