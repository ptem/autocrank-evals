#!/usr/bin/env python3
"""Run autocrank-evals suites against a real compiled autocrank binary."""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
import sys
import tempfile
import time
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

from materialize import build_isolated_env, materialize_item
from schema import BenchmarkItem, discover_items
from score import score_trial
from stats import summarize_item_trials, wilson_ci


def check_bwrap_preflight() -> tuple[bool, str]:
    """Fail-loud probe matching autocrank's Linux bwrap sandbox check."""
    bwrap = shutil.which("bwrap")
    if not bwrap:
        return (False, "bwrap binary not found on PATH")
    res = subprocess.run(
        [
            bwrap,
            "--unshare-net",
            "--unshare-pid",
            "--unshare-ipc",
            "--unshare-uts",
            "--unshare-cgroup-try",
            "--cap-drop",
            "ALL",
            "--ro-bind",
            "/",
            "/",
            "--",
            "/bin/sh",
            "-c",
            "echo ok",
        ],
        capture_output=True,
        text=True,
        check=False,
    )
    if res.returncode != 0 or "ok" not in res.stdout:
        return (False, res.stderr.strip() or f"bwrap probe exited {res.returncode}")
    return (True, "bwrap ok")


def get_git_sha(bin_path: Path) -> str:
    probe = bin_path.resolve()
    for parent in probe.parents:
        if (parent / ".git").exists():
            res = subprocess.run(
                ["git", "-C", str(parent), "rev-parse", "--short=12", "HEAD"],
                capture_output=True,
                text=True,
                check=False,
            )
            if res.returncode == 0:
                return res.stdout.strip()
    return "unknown"


def _build_cli_command(
    item: BenchmarkItem,
    ws_dir: Path,
    autocrank_bin: Path,
    *,
    driver: str,
    model: str | None,
    effort: str,
    eval_mode: str,
    skip_prechecks: bool,
) -> list[str]:
    base = [str(autocrank_bin), "--root", str(ws_dir)]
    if item.surface == "card_referee":
        cmd = [*base, "referee", "run", str(item.target["thread"]), str(item.target["claim"])]
        cmd.extend(["--driver", driver, "--effort", effort, "--json"])
        if model:
            cmd.extend(["--model", model])
        if eval_mode == "off":
            cmd.append("--no-eval")
        if skip_prechecks:
            cmd.append("--skip-prechecks")
        return cmd
    if item.surface == "card_fidelity":
        cmd = [*base, "referee", "fidelity", str(item.target["thread"]), str(item.target["claim"])]
        if item.target.get("against_excerpt"):
            cmd.append("--against-excerpt")
        elif item.target.get("against"):
            cmd.extend(["--against", str(item.target["against"])])
        cmd.extend(["--driver", driver, "--effort", effort, "--json"])
        if model:
            cmd.extend(["--model", model])
        return cmd
    if item.surface == "seam_audit":
        cmd = [*base, "manuscript", "verify", str(item.target["slug"])]
        if item.target.get("path"):
            cmd.append(str(item.target["path"]))
        cmd.extend(["--driver", driver, "--effort", effort, "--json"])
        if model:
            cmd.extend(["--model", model])
        if skip_prechecks:
            cmd.append("--skip-prechecks")
        return cmd
    if item.surface in {"slot_fidelity", "slot_proof"}:
        sub = "fidelity" if item.surface == "slot_fidelity" else "audit-proof"
        cmd = [*base, "manuscript", sub, str(item.target["slug"]), str(item.target["slot"])]
        cmd.extend(["--driver", driver, "--effort", effort, "--json"])
        if model:
            cmd.extend(["--model", model])
        return cmd
    raise ValueError(f"surface `{item.surface}` is not yet wired to autocrank CLI")


def _extract_json_payload(stdout: str) -> dict[str, Any] | None:
    text = stdout.strip()
    if not text:
        return None
    try:
        parsed = json.loads(text)
        if isinstance(parsed, dict):
            return parsed
    except json.JSONDecodeError:
        pass
    # Fallback: locate final top-level JSON object in case a wrapper printed prelude lines.
    idx = text.rfind("\n{")
    if idx != -1:
        try:
            parsed = json.loads(text[idx + 1 :])
            if isinstance(parsed, dict):
                return parsed
        except json.JSONDecodeError:
            return None
    return None


def _load_latest_ledger(ws_dir: Path) -> dict[str, Any] | None:
    runs_dir = ws_dir / ".ledger" / "runs"
    if not runs_dir.is_dir():
        return None
    files = sorted(runs_dir.glob("*.json"))
    if not files:
        return None
    try:
        return json.loads(files[-1].read_text(encoding="utf-8"))
    except Exception:
        return None


def run_single_trial(
    item: BenchmarkItem,
    trial_idx: int,
    *,
    autocrank_bin: Path,
    driver: str,
    model: str | None,
    effort: str,
    eval_mode: str,
    max_eval_rounds: int,
    variant: str,
    drivers_toml: str | None,
    skip_prechecks: bool,
    allow_api_billing: bool,
    timeout_secs: int,
) -> dict[str, Any]:
    t0 = time.monotonic()
    with tempfile.TemporaryDirectory(prefix=f"ac-eval-{item.id}-t{trial_idx}-") as tmp:
        tmp_path = Path(tmp)
        mat = materialize_item(
            item,
            tmp_path,
            autocrank_bin=autocrank_bin,
            variant=variant,
            eval_mode=eval_mode,
            max_eval_rounds=max_eval_rounds,
            drivers_toml=drivers_toml,
            allow_api_billing=allow_api_billing,
        )
        env = build_isolated_env(
            mat.config_dir,
            mat.spool_dir,
            allow_api_billing=allow_api_billing,
        )
        cmd = _build_cli_command(
            item,
            mat.ws_dir,
            autocrank_bin,
            driver=driver,
            model=model,
            effort=effort,
            eval_mode=eval_mode,
            skip_prechecks=skip_prechecks,
        )
        try:
            res = subprocess.run(
                cmd,
                env=env,
                capture_output=True,
                text=True,
                timeout=timeout_secs,
                check=False,
            )
        except subprocess.TimeoutExpired as exc:
            wall_ms = int((time.monotonic() - t0) * 1000)
            rec = {
                "item_id": item.id,
                "surface": item.surface,
                "split": item.split,
                "subtype": item.subtype,
                "is_negative_control": item.is_negative_control,
                "variant": variant,
                "trial": trial_idx,
                "status": "timeout",
                "exit_code": None,
                "wall_ms": wall_ms,
                "verdict": None,
                "error": f"subprocess timed out after {timeout_secs}s",
                "stdout_tail": (exc.stdout or "")[-2000:] if isinstance(exc.stdout, str) else "",
                "stderr_tail": (exc.stderr or "")[-2000:] if isinstance(exc.stderr, str) else "",
            }
            rec["score"] = score_trial(item, rec)
            return rec

        wall_ms = int((time.monotonic() - t0) * 1000)
        payload = _extract_json_payload(res.stdout)
        ledger = _load_latest_ledger(mat.ws_dir)

        # Unpack slot array shape cleanly for single-slot manuscript audits.
        slot_row: dict[str, Any] | None = None
        if payload and item.surface in {"slot_fidelity", "slot_proof"}:
            rows = payload.get("results") or []
            if rows and isinstance(rows[0], dict):
                slot_row = rows[0]

        src = slot_row if slot_row is not None else (payload or {})
        verdict = src.get("verdict")
        blocked_pre = bool(payload.get("blocked_by_precheck", False)) if payload else False
        reviewer = str(src.get("reviewer") or (payload or {}).get("reviewer") or "")

        if blocked_pre or reviewer in {"precheck:deterministic", "precheck:manuscript"}:
            status = "precheck_blocked"
        elif verdict:
            status = "ok"
        elif ledger and str(ledger.get("raw_outcome", "")).lower() == "parse_error":
            status = "parse_error"
        else:
            status = "error"

        requests = src.get("requests") or (ledger.get("requests") if ledger else []) or []
        in_tok = sum(int(r.get("input_tokens", 0)) for r in requests)
        cw_tok = sum(int(r.get("cache_write_tokens", 0)) for r in requests)
        cr_tok = sum(int(r.get("cache_read_tokens", 0)) for r in requests)
        out_tok = sum(int(r.get("output_tokens", 0)) for r in requests)

        rec: dict[str, Any] = {
            "item_id": item.id,
            "surface": item.surface,
            "split": item.split,
            "subtype": item.subtype,
            "is_negative_control": item.is_negative_control,
            "variant": variant,
            "trial": trial_idx,
            "status": status,
            "exit_code": res.returncode,
            "wall_ms": int(src.get("wall_ms") or wall_ms),
            "verdict": verdict,
            "reviewer": reviewer or None,
            "driver": src.get("driver") or driver,
            "model": src.get("model") or model,
            "effort": src.get("effort") or effort,
            "notes": src.get("notes") or src.get("summary") or "",
            "unanchored_quote": bool(src.get("unanchored_quote", False)),
            "proof_audit": src.get("proof_audit"),
            "check_audit": src.get("check_audit"),
            "excerpt_coverage": src.get("excerpt_coverage"),
            "eval_runtime_backend": src.get("eval_runtime_backend"),
            "eval_runs_count": len(src.get("eval_runs") or []),
            "truncated_items_count": len(src.get("truncated_items") or []),
            "policy_flags": list(src.get("policy_flags") or (ledger.get("policy_flags") if ledger else []) or []),
            "warnings": list(src.get("warnings") or []),
            "tokens": {
                "input": in_tok,
                "cache_write": cw_tok,
                "cache_read": cr_tok,
                "output": out_tok,
            },
            "stderr_tail": res.stderr[-2000:],
        }
        rec["score"] = score_trial(item, rec)
        return rec


def summarize_results(records: list[dict[str, Any]]) -> dict[str, Any]:
    by_item: dict[str, list[dict[str, Any]]] = {}
    for rec in records:
        by_item.setdefault(rec["item_id"], []).append(rec)

    buggy_majority = 0
    buggy_n = 0
    ctrl_fp_majority = 0
    ctrl_n = 0
    overall_majority = 0
    overall_n = 0
    flag_counts: dict[str, int] = {}
    status_counts: dict[str, int] = {}
    total_tokens = {"input": 0, "cache_write": 0, "cache_read": 0, "output": 0}
    total_wall_ms = 0

    for rec in records:
        st = rec["status"]
        status_counts[st] = status_counts.get(st, 0) + 1
        for fl in rec.get("policy_flags", []):
            flag_counts[fl] = flag_counts.get(fl, 0) + 1
        toks = rec.get("tokens", {})
        for k in total_tokens:
            total_tokens[k] += int(toks.get(k, 0))
        total_wall_ms += int(rec.get("wall_ms", 0))

    per_item_summary: dict[str, Any] = {}
    for item_id, item_recs in sorted(by_item.items()):
        sample = item_recs[0]
        agg = summarize_item_trials([bool(r["score"]["primary_correct"]) for r in item_recs])
        per_item_summary[item_id] = {
            "surface": sample["surface"],
            "split": sample["split"],
            "subtype": sample["subtype"],
            "is_negative_control": sample["is_negative_control"],
            **agg,
            "verdicts": [r.get("verdict") for r in item_recs],
            "statuses": [r.get("status") for r in item_recs],
        }
        overall_n += 1
        if agg["majority"]:
            overall_majority += 1
        if sample["surface"] in {"card_referee", "slot_proof", "seam_audit"}:
            if sample["is_negative_control"]:
                ctrl_n += 1
                if not agg["majority"]:
                    ctrl_fp_majority += 1
            else:
                buggy_n += 1
                if agg["majority"]:
                    buggy_majority += 1

    return {
        "items": overall_n,
        "trials": len(records),
        "overall_majority": wilson_ci(overall_majority, overall_n).__dict__,
        "buggy_catch_majority": wilson_ci(buggy_majority, buggy_n).__dict__,
        "control_fpr_majority": wilson_ci(ctrl_fp_majority, ctrl_n).__dict__,
        "status_counts": status_counts,
        "policy_flag_counts": flag_counts,
        "total_tokens": total_tokens,
        "total_wall_ms": total_wall_ms,
        "per_item": per_item_summary,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description="Run autocrank-evals suite")
    parser.add_argument("--corpus", type=Path, default=Path("corpus"))
    parser.add_argument("--autocrank-bin", type=Path, required=True)
    parser.add_argument("--out", type=Path, required=True, help="Output directory under runs/")
    parser.add_argument("--split", action="append", default=None, help="dev | holdout | private")
    parser.add_argument("--surface", action="append", default=None)
    parser.add_argument("--id", action="append", default=None)
    parser.add_argument("--include-smoke", action="store_true", default=False)
    parser.add_argument("--variant", choices=["canonical", "alpha_rename"], default="canonical")
    parser.add_argument("--k", type=int, default=1)
    parser.add_argument("--driver", required=True)
    parser.add_argument("--model", default=None)
    parser.add_argument("--effort", default="high")
    parser.add_argument("--eval-mode", choices=["auto", "off"], default="auto")
    parser.add_argument("--max-eval-rounds", type=int, default=3)
    parser.add_argument("--drivers-toml", type=Path, default=None, help="Optional custom drivers.toml for isolated config")
    parser.add_argument("--skip-prechecks", action="store_true")
    parser.add_argument("--allow-api-billing", action="store_true")
    parser.add_argument("--allow-no-sandbox", action="store_true", help="Do not fail upfront if bwrap preflight fails")
    parser.add_argument("--timeout-secs", type=int, default=960)
    args = parser.parse_args()

    autocrank_bin = args.autocrank_bin.resolve()
    if not autocrank_bin.is_file():
        print(f"FAIL: autocrank binary not found: {autocrank_bin}", file=sys.stderr)
        return 2

    if args.eval_mode == "auto" and not args.allow_no_sandbox:
        ok, msg = check_bwrap_preflight()
        if not ok:
            print(
                f"FAIL: --eval-mode auto preflight failed ({msg}). "
                "Re-run outside a nested sandbox, pass --eval-mode off, or pass --allow-no-sandbox.",
                file=sys.stderr,
            )
            return 2

    items = discover_items(
        args.corpus.resolve(),
        splits=set(args.split) if args.split else None,
        surfaces=set(args.surface) if args.surface else None,
        ids=set(args.id) if args.id else None,
        include_smoke=args.include_smoke or bool(args.id),
    )
    if args.variant == "alpha_rename":
        items = [it for it in items if it.has_alpha_rename_variant]
    if not items:
        print("FAIL: zero items matched filters", file=sys.stderr)
        return 1

    drivers_toml_text = args.drivers_toml.read_text(encoding="utf-8") if args.drivers_toml else None
    out_dir = args.out.resolve()
    out_dir.mkdir(parents=True, exist_ok=True)
    meta = {
        "started_at": datetime.now(timezone.utc).isoformat(),
        "autocrank_bin": str(autocrank_bin),
        "autocrank_git_sha": get_git_sha(autocrank_bin),
        "driver": args.driver,
        "model": args.model,
        "effort": args.effort,
        "eval_mode": args.eval_mode,
        "max_eval_rounds": args.max_eval_rounds,
        "variant": args.variant,
        "k": args.k,
        "item_ids": [it.id for it in items],
    }
    (out_dir / "meta.json").write_text(json.dumps(meta, indent=2) + "\n", encoding="utf-8")

    results_path = out_dir / "results.jsonl"
    records: list[dict[str, Any]] = []
    with results_path.open("w", encoding="utf-8") as fh:
        for item in items:
            for t in range(1, args.k + 1):
                rec = run_single_trial(
                    item,
                    t,
                    autocrank_bin=autocrank_bin,
                    driver=args.driver,
                    model=args.model,
                    effort=args.effort,
                    eval_mode=args.eval_mode,
                    max_eval_rounds=args.max_eval_rounds,
                    variant=args.variant,
                    drivers_toml=drivers_toml_text,
                    skip_prechecks=args.skip_prechecks,
                    allow_api_billing=args.allow_api_billing,
                    timeout_secs=args.timeout_secs,
                )
                records.append(rec)
                fh.write(json.dumps(rec) + "\n")
                fh.flush()
                ok_tag = "OK" if rec["score"]["primary_correct"] else "MISS"
                print(
                    f"[{ok_tag}] {item.id} (trial {t}/{args.k}): "
                    f"status={rec['status']} verdict={rec['verdict']} wall={rec['wall_ms']}ms"
                )

    summary = summarize_results(records)
    (out_dir / "summary.json").write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
    om = summary["overall_majority"]
    print(
        f"\nSummary ({summary['items']} items, {summary['trials']} trials): "
        f"overall={100.0 * om['rate']:.1f}% ({om['k']}/{om['n']}, "
        f"95% Wilson CI [{100.0 * om['lo']:.1f}%, {100.0 * om['hi']:.1f}%])"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
