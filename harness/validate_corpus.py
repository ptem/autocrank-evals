#!/usr/bin/env python3
"""Validate corpus item.toml schemas, anonymization, workspace materialization, and manifest."""

from __future__ import annotations

import argparse
import json
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from materialize import materialize_item
from schema import (
    build_manifest,
    check_anonymization,
    discover_items,
    verify_manifest,
)


def main() -> int:
    parser = argparse.ArgumentParser(description="Validate autocrank-evals benchmark corpus")
    parser.add_argument("corpus", type=Path, help="Path to corpus/ directory")
    parser.add_argument(
        "--autocrank-bin",
        type=Path,
        required=True,
        help="Path to compiled autocrank binary",
    )
    parser.add_argument(
        "--manifest",
        type=Path,
        default=None,
        help="Optional manifest.lock.json path (defaults to <corpus>/../manifest.lock.json if present)",
    )
    parser.add_argument(
        "--write-manifest",
        action="store_true",
        help="Write/refresh manifest.lock.json after all validations pass",
    )
    parser.add_argument(
        "--check-manifest",
        action="store_true",
        help="Verify manifest.lock.json hashes match disk exactly",
    )
    args = parser.parse_args()

    corpus_root = args.corpus.resolve()
    autocrank_bin = args.autocrank_bin.resolve()
    if not autocrank_bin.is_file():
        print(f"FAIL: autocrank binary not found: {autocrank_bin}", file=sys.stderr)
        return 2

    items = discover_items(corpus_root)
    if not items:
        print(f"FAIL: no item.toml files found under {corpus_root}", file=sys.stderr)
        return 1

    errors: list[str] = []
    for item in items:
        anon_hits = check_anonymization(item)
        errors.extend(anon_hits)

        variants = ["canonical"]
        if item.has_alpha_rename_variant:
            variants.append("alpha_rename")

        for variant in variants:
            with tempfile.TemporaryDirectory(prefix=f"ac-eval-val-{item.id}-") as tmp:
                try:
                    mat = materialize_item(
                        item,
                        Path(tmp),
                        autocrank_bin=autocrank_bin,
                        variant=variant,
                        eval_mode="off",
                    )
                except Exception as exc:
                    errors.append(f"{item.id} ({variant}): materialization failed: {exc}")
                    continue

                if item.expected_precheck_clean and not mat.precheck_ok:
                    errors.append(
                        f"{item.id} ({variant}): unexpected precheck blocker:\n"
                        f"{mat.precheck_stderr.strip() or mat.precheck_stdout.strip()}"
                    )
                elif not item.expected_precheck_clean and mat.precheck_ok:
                    errors.append(f"{item.id} ({variant}): expected precheck blocker, but precheck passed")

    manifest_path = args.manifest or (corpus_root.parent / "manifest.lock.json")
    if args.check_manifest:
        errors.extend(verify_manifest(corpus_root, manifest_path))

    if errors:
        print(f"FAILED corpus validation ({len(errors)} error(s)):", file=sys.stderr)
        for err in errors:
            print(f"  - {err}", file=sys.stderr)
        return 1

    if args.write_manifest:
        manifest = build_manifest(corpus_root)
        manifest_path.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        print(f"Wrote {manifest_path} ({len(manifest['items'])} non-private item(s)).")

    by_split: dict[str, int] = {}
    for item in items:
        by_split[item.split] = by_split.get(item.split, 0) + 1
    split_desc = ", ".join(f"{k}={v}" for k, v in sorted(by_split.items()))
    print(f"OK: validated {len(items)} item(s) ({split_desc}).")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
