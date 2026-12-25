"""Schema validation, anonymization linting, and SHA-256 manifest helpers for autocrank-evals."""

from __future__ import annotations

import hashlib
import json
import re
import tomllib
from dataclasses import dataclass, field
from pathlib import Path
from typing import Any

VALID_SURFACES = frozenset(
    {
        "card_referee",
        "card_fidelity",
        "slot_fidelity",
        "slot_proof",
        "seam_audit",
        "triage_s1",
        "triage_s2",
        "triage_s3",
    }
)
VALID_SPLITS = frozenset({"dev", "holdout", "private"})
VALID_PROVENANCE_KINDS = frozenset(
    {
        "smoke",
        "arxiv_diff",
        "erratum",
        "stacks_commit",
        "kerodon_commit",
        "mathlib_pr",
        "workspace_private",
    }
)
VALID_BINARY_LABELS = frozenset({"catch", "pass"})
VALID_FIDELITY_VERDICTS = frozenset(
    {"EQUIVALENT", "STRONGER", "WEAKENED", "DIFFERENT", "ABSTAIN"}
)
VALID_REFEREE_VERDICTS = frozenset({"PASS", "GAP", "FAIL", "ABSTAIN"})
VALID_MANUSCRIPT_VERDICTS = frozenset({"PASS", "NEEDS_REVISION", "FAIL"})

# Patterns that must not leak into anonymized workspace files.
ANONYMIZATION_PATTERNS: tuple[tuple[str, re.Pattern[str]], ...] = (
    ("arxiv_id", re.compile(r"\barXiv\s*:\s*\d{4}\.\d{4,5}", re.IGNORECASE)),
    ("doi_prefix", re.compile(r"\b10\.\d{4,9}/\S+")),
    ("stacks_tag", re.compile(r"\bTag\s+[0-9A-Z]{4}\b")),
    ("corrigendum_word", re.compile(r"\b(corrigendum|erratum|errata)\b", re.IGNORECASE)),
)


@dataclass(frozen=True)
class BenchmarkItem:
    item_dir: Path
    schema_version: int
    id: str
    surface: str
    split: str
    vintage: str
    domain: str
    subtype: str
    is_negative_control: bool
    smoke: bool
    requires_eval: bool
    expected_precheck_clean: bool
    has_alpha_rename_variant: bool
    target: dict[str, Any]
    provenance: dict[str, Any]
    ground_truth: dict[str, Any]
    allow_anonymization_exceptions: tuple[str, ...] = field(default_factory=tuple)

    @property
    def workspace_dir(self) -> Path:
        return self.item_dir / "workspace"

    @property
    def git_history_dir(self) -> Path:
        return self.item_dir / "git_history"

    @property
    def alpha_rename_dir(self) -> Path:
        return self.item_dir / "variant_alpha_rename"


def load_item(item_dir: Path) -> BenchmarkItem:
    toml_path = item_dir / "item.toml"
    if not toml_path.is_file():
        raise ValueError(f"missing item.toml in {item_dir}")
    data = tomllib.loads(toml_path.read_text(encoding="utf-8"))

    schema_version = data.get("schema_version")
    if schema_version != 1:
        raise ValueError(f"{toml_path}: unsupported schema_version={schema_version!r} (expected 1)")

    item_id = str(data.get("id", "")).strip()
    if not item_id:
        raise ValueError(f"{toml_path}: missing non-empty `id`")
    if item_id != item_dir.name:
        raise ValueError(f"{toml_path}: `id` ({item_id}) must match directory name ({item_dir.name})")

    surface = str(data.get("surface", "")).strip()
    if surface not in VALID_SURFACES:
        raise ValueError(f"{toml_path}: invalid surface {surface!r}")

    split = str(data.get("split", "")).strip()
    if split not in VALID_SPLITS:
        raise ValueError(f"{toml_path}: invalid split {split!r}")

    provenance = data.get("provenance")
    if not isinstance(provenance, dict):
        raise ValueError(f"{toml_path}: missing [provenance] table")
    prov_kind = str(provenance.get("kind", "")).strip()
    if prov_kind not in VALID_PROVENANCE_KINDS:
        raise ValueError(f"{toml_path}: invalid provenance.kind {prov_kind!r}")
    if split == "holdout" and prov_kind == "smoke":
        raise ValueError(f"{toml_path}: smoke items cannot belong to holdout split")
    if split == "holdout" and not str(provenance.get("verified_by", "")).strip():
        raise ValueError(f"{toml_path}: holdout item must record provenance.verified_by")

    target = data.get("target")
    if not isinstance(target, dict):
        raise ValueError(f"{toml_path}: missing [target] table")

    ground_truth = data.get("ground_truth")
    if not isinstance(ground_truth, dict):
        raise ValueError(f"{toml_path}: missing [ground_truth] table")
    _validate_ground_truth(toml_path, surface, ground_truth)

    has_alpha = bool(data.get("has_alpha_rename_variant", False))
    if has_alpha and not (item_dir / "variant_alpha_rename").is_dir():
        raise ValueError(f"{toml_path}: has_alpha_rename_variant=true but variant_alpha_rename/ missing")

    if not (item_dir / "workspace").is_dir():
        raise ValueError(f"{toml_path}: missing workspace/ directory")

    exceptions = tuple(str(x) for x in data.get("allow_anonymization_exceptions", []))
    return BenchmarkItem(
        item_dir=item_dir.resolve(),
        schema_version=1,
        id=item_id,
        surface=surface,
        split=split,
        vintage=str(data.get("vintage", "unknown")),
        domain=str(data.get("domain", "general")),
        subtype=str(data.get("subtype", "unspecified")),
        is_negative_control=bool(data.get("is_negative_control", False)),
        smoke=bool(data.get("smoke", prov_kind == "smoke")),
        requires_eval=bool(data.get("requires_eval", False)),
        expected_precheck_clean=bool(data.get("expected_precheck_clean", True)),
        has_alpha_rename_variant=has_alpha,
        target=target,
        provenance=provenance,
        ground_truth=ground_truth,
        allow_anonymization_exceptions=exceptions,
    )


def _validate_ground_truth(toml_path: Path, surface: str, gt: dict[str, Any]) -> None:
    if surface in {"card_referee", "slot_proof", "seam_audit"}:
        lbl = str(gt.get("binary_label", "")).strip().lower()
        if lbl not in VALID_BINARY_LABELS:
            raise ValueError(f"{toml_path}: ground_truth.binary_label must be 'catch' or 'pass'")
        if not str(gt.get("explanation", "")).strip():
            raise ValueError(f"{toml_path}: ground_truth.explanation is required")
    elif surface in {"card_fidelity", "slot_fidelity"}:
        ev = str(gt.get("expected_verdict", "")).strip().upper()
        if ev not in VALID_FIDELITY_VERDICTS:
            raise ValueError(f"{toml_path}: ground_truth.expected_verdict={ev!r} invalid")
        if not str(gt.get("explanation", "")).strip():
            raise ValueError(f"{toml_path}: ground_truth.explanation is required")


def discover_items(
    corpus_root: Path,
    *,
    splits: set[str] | None = None,
    surfaces: set[str] | None = None,
    ids: set[str] | None = None,
    include_smoke: bool = True,
) -> list[BenchmarkItem]:
    items: list[BenchmarkItem] = []
    seen_ids: set[str] = set()
    for toml_path in sorted(corpus_root.rglob("item.toml")):
        item = load_item(toml_path.parent)
        if item.id in seen_ids:
            raise ValueError(f"duplicate item id `{item.id}` at {toml_path}")
        seen_ids.add(item.id)
        if splits is not None and item.split not in splits:
            continue
        if surfaces is not None and item.surface not in surfaces:
            continue
        if ids is not None and item.id not in ids:
            continue
        if not include_smoke and item.smoke:
            continue
        items.append(item)
    return items


def check_anonymization(item: BenchmarkItem) -> list[str]:
    """Scan workspace/ and git_history/ for leaked real paper identifiers or erratum words."""
    findings: list[str] = []
    scan_roots = [item.workspace_dir]
    if item.git_history_dir.is_dir():
        scan_roots.append(item.git_history_dir)
    if item.alpha_rename_dir.is_dir():
        scan_roots.append(item.alpha_rename_dir)

    for root in scan_roots:
        for path in sorted(root.rglob("*")):
            if not path.is_file():
                continue
            try:
                text = path.read_text(encoding="utf-8")
            except UnicodeDecodeError:
                continue
            rel = path.relative_to(item.item_dir).as_posix()
            for rule_name, pat in ANONYMIZATION_PATTERNS:
                if rule_name in item.allow_anonymization_exceptions:
                    continue
                for m in pat.finditer(text):
                    findings.append(f"{item.id}:{rel}: matched `{rule_name}` ({m.group(0)!r})")
    return findings


def compute_item_digest(item_dir: Path) -> str:
    """Deterministic SHA-256 over all files inside an item directory."""
    h = hashlib.sha256()
    for path in sorted(item_dir.rglob("*")):
        if not path.is_file():
            continue
        rel = path.relative_to(item_dir).as_posix()
        data = path.read_bytes()
        h.update(f"FILE:{rel}:{len(data)}\n".encode("utf-8"))
        h.update(data)
        h.update(b"\n")
    return h.hexdigest()


def build_manifest(corpus_root: Path) -> dict[str, Any]:
    items = discover_items(corpus_root)
    entries: dict[str, dict[str, str]] = {}
    for item in items:
        if item.split == "private":
            continue
        entries[item.id] = {
            "surface": item.surface,
            "split": item.split,
            "rel_dir": item.item_dir.relative_to(corpus_root.resolve()).as_posix(),
            "sha256": compute_item_digest(item.item_dir),
        }
    return {"schema_version": 1, "items": entries}


def verify_manifest(corpus_root: Path, manifest_path: Path) -> list[str]:
    if not manifest_path.is_file():
        return [f"manifest file not found: {manifest_path}"]
    expected = json.loads(manifest_path.read_text(encoding="utf-8"))
    actual = build_manifest(corpus_root)
    errors: list[str] = []
    exp_items = expected.get("items", {})
    act_items = actual.get("items", {})
    for item_id, exp_meta in sorted(exp_items.items()):
        if item_id not in act_items:
            errors.append(f"manifest item missing on disk: {item_id}")
        elif act_items[item_id]["sha256"] != exp_meta["sha256"]:
            errors.append(
                f"manifest hash drift for {item_id} (split={exp_meta.get('split')}): "
                f"expected {exp_meta['sha256'][:12]}, got {act_items[item_id]['sha256'][:12]}"
            )
    for item_id in sorted(act_items):
        if item_id not in exp_items:
            errors.append(f"unmanifested item on disk: {item_id}")
    return errors
