#!/usr/bin/env python3
"""Compare two autocrank-evals run directories with paired bootstrap and exact McNemar."""

from __future__ import annotations

import argparse
import json
import sys
from pathlib import Path
from typing import Any

sys.path.insert(0, str(Path(__file__).resolve().parent))

from stats import mcnemar_exact, paired_bootstrap_ci, wilson_ci


def _load_summary(run_dir: Path) -> tuple[dict[str, Any], dict[str, Any]]:
    meta = json.loads((run_dir / "meta.json").read_text(encoding="utf-8"))
    summary = json.loads((run_dir / "summary.json").read_text(encoding="utf-8"))
    return meta, summary


def main() -> int:
    parser = argparse.ArgumentParser(description="Compare two autocrank-evals runs")
    parser.add_argument("run_a", type=Path, help="Baseline run directory")
    parser.add_argument("run_b", type=Path, help="Candidate run directory")
    parser.add_argument("--bootstrap", type=int, default=10_000)
    parser.add_argument("--seed", type=int, default=0)
    args = parser.parse_args()

    meta_a, sum_a = _load_summary(args.run_a)
    meta_b, sum_b = _load_summary(args.run_b)

    items_a = sum_a["per_item"]
    items_b = sum_b["per_item"]
    common = sorted(set(items_a) & set(items_b))
    if not common:
        print("FAIL: no overlapping item_ids between run_a and run_b", file=sys.stderr)
        return 1

    scores_a = [float(items_a[i]["mean"]) for i in common]
    scores_b = [float(items_b[i]["mean"]) for i in common]
    maj_a = [bool(items_a[i]["majority"]) for i in common]
    maj_b = [bool(items_b[i]["majority"]) for i in common]

    b_only = sum(1 for a, b in zip(maj_a, maj_b) if (not a) and b)
    a_only = sum(1 for a, b in zip(maj_a, maj_b) if a and (not b))
    p_mcnemar = mcnemar_exact(a_only, b_only)
    boot = paired_bootstrap_ci(scores_a, scores_b, num_resamples=args.bootstrap, seed=args.seed)

    ci_a = wilson_ci(sum(maj_a), len(common))
    ci_b = wilson_ci(sum(maj_b), len(common))

    print(f"# Comparison: {args.run_a.name} -> {args.run_b.name}")
    print(f"- Run A: driver={meta_a.get('driver')} model={meta_a.get('model')} eval={meta_a.get('eval_mode')} sha={meta_a.get('autocrank_git_sha')}")
    print(f"- Run B: driver={meta_b.get('driver')} model={meta_b.get('model')} eval={meta_b.get('eval_mode')} sha={meta_b.get('autocrank_git_sha')}")
    print(f"- Matched items: {len(common)}")
    print(f"- Run A majority accuracy: {ci_a.format_pct()}")
    print(f"- Run B majority accuracy: {ci_b.format_pct()}")
    print(f"- Paired mean delta (B - A): {boot.format_pp()}")
    print(f"- Majority flips: +{b_only} gained, -{a_only} lost (exact McNemar p={p_mcnemar:.4f})")

    flips = [
        (i, items_a[i]["verdicts"], items_b[i]["verdicts"])
        for i in common
        if bool(items_a[i]["majority"]) != bool(items_b[i]["majority"])
    ]
    if flips:
        print("\n## Item Flips")
        for item_id, va, vb in flips:
            direction = "GAIN" if items_b[item_id]["majority"] else "LOSS"
            print(f"- [{direction}] `{item_id}`: {va} -> {vb}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
