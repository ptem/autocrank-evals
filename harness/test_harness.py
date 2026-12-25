"""Unit and integration tests for autocrank-evals harness."""

from __future__ import annotations

import json
import os
import stat
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

HARNESS_DIR = Path(__file__).resolve().parent
REPO_ROOT = HARNESS_DIR.parent
sys.path.insert(0, str(HARNESS_DIR))

from schema import check_anonymization, discover_items
from score import anchors_match_any_valid_set, score_trial
from stats import mcnemar_exact, paired_bootstrap_ci, summarize_item_trials, wilson_ci


class StatsTests(unittest.TestCase):
    def test_wilson_ci_exact_boundaries(self) -> None:
        ci = wilson_ci(0, 20)
        self.assertEqual(ci.rate, 0.0)
        self.assertAlmostEqual(ci.lo, 0.0, places=6)
        self.assertAlmostEqual(ci.hi, 0.1611, places=3)

        ci_full = wilson_ci(10, 10)
        self.assertEqual(ci_full.rate, 1.0)
        self.assertLess(ci_full.lo, 1.0)
        self.assertEqual(ci_full.hi, 1.0)

    def test_mcnemar_exact_values(self) -> None:
        self.assertAlmostEqual(mcnemar_exact(6, 0), 2 / 64, places=6)
        self.assertAlmostEqual(mcnemar_exact(5, 0), 2 / 32, places=6)
        self.assertEqual(mcnemar_exact(0, 0), 1.0)

    def test_paired_bootstrap_deterministic_and_item_level(self) -> None:
        a = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0]
        b = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0]
        ci1 = paired_bootstrap_ci(a, b, num_resamples=2000, seed=42)
        ci2 = paired_bootstrap_ci(a, b, num_resamples=2000, seed=42)
        self.assertEqual(ci1, ci2)
        self.assertGreater(ci1.delta, 0.6)
        self.assertGreater(ci1.lo, 0.0)

        agg = summarize_item_trials([True, False, True])
        self.assertEqual(agg["k"], 3)
        self.assertEqual(agg["hits"], 2)
        self.assertFalse(agg["strict"])
        self.assertTrue(agg["majority"])
        self.assertTrue(agg["pass_at_k"])


class ScoreTests(unittest.TestCase):
    def test_multi_anchor_union_matches_statement_or_proof(self) -> None:
        self.assertTrue(
            anchors_match_any_valid_set(
                'Critical errors: [S:1] "compact subset" — false without Hausdorff',
                [["S:1", "P:2-4"]],
            )
        )
        self.assertTrue(
            anchors_match_any_valid_set(
                'Gaps: [P:3] "choose disjoint open neighborhoods" — requires T2',
                [["S:1", "P:2-4"]],
            )
        )
        self.assertFalse(
            anchors_match_any_valid_set(
                'Gaps: [P:20] "unrelated"',
                [["S:1", "P:2-4"]],
            )
        )

    def test_card_referee_and_fidelity_scoring(self) -> None:
        items = {it.id: it for it in discover_items(REPO_ROOT / "corpus")}
        buggy = items["smoke-001-missing-hausdorff"]
        s1 = score_trial(
            buggy,
            {
                "status": "ok",
                "verdict": "FAIL",
                "proof_audit": "FAIL",
                "notes": '[P:2] "choose disjoint open neighborhoods" — needs Hausdorff',
                "policy_flags": ["parse_retry"],
            },
        )
        self.assertTrue(s1["primary_correct"])
        self.assertTrue(s1["anchor_matched"])
        self.assertTrue(s1["subcheck_matched"])
        self.assertTrue(s1["had_parse_retry"])

        fid = items["smoke-003-added-hypothesis-weakened"]
        s2 = score_trial(
            fid,
            {
                "status": "ok",
                "verdict": "WEAKENED",
                "notes": '[BEFORE:1] "finite group" vs [AFTER:1] "finite abelian group"',
                "policy_flags": [],
            },
        )
        self.assertTrue(s2["primary_correct"])
        self.assertTrue(s2["anchor_matched"])


class SmokeEndToEndTests(unittest.TestCase):
    def test_validate_run_and_compare_against_real_autocrank_binary(self) -> None:
        autocrank_bin = Path(
            os.environ.get(
                "AUTOCRANK_BIN",
                str(REPO_ROOT.parent / "autocrank" / "target" / "debug" / "autocrank"),
            )
        )
        if not autocrank_bin.is_file():
            self.skipTest(f"compiled autocrank binary not found at {autocrank_bin}")

        # 1. Corpus validation
        val_res = subprocess.run(
            [
                sys.executable,
                str(HARNESS_DIR / "validate_corpus.py"),
                str(REPO_ROOT / "corpus"),
                "--autocrank-bin",
                str(autocrank_bin),
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        self.assertEqual(val_res.returncode, 0, f"validate_corpus failed:\n{val_res.stdout}\n{val_res.stderr}")

        # 2. End-to-end run with deterministic mock CLI driver + compare
        with tempfile.TemporaryDirectory(prefix="ac-evals-test-") as tmp:
            tmp_path = Path(tmp)
            mock_cli = tmp_path / "mock-ref.sh"
            mock_cli.write_text(
                """#!/bin/sh
PROMPT="$(cat)"
case "$PROMPT" in
  *"Statement Fidelity Audit"*)
    printf '```autocrank-fidelity\\nVERDICT: WEAKENED\\nCHANGES: [BEFORE:1] "finite group" vs [AFTER:1] "finite abelian group" — added hypothesis\\nABSTAIN_REASON: none\\nSUMMARY: Adding abelian weakens the statement.\\n```\\n'
    ;;
  *"choose disjoint open neighborhoods"*)
    printf '```autocrank-verdict\\nVERDICT: FAIL\\nPROOF_AUDIT: FAIL\\nCHECK_AUDIT: N/A\\nEXCERPT_COVERAGE: N/A\\nCRITICAL_ERRORS: [P:2] "choose disjoint open neighborhoods" — assumes Hausdorff\\nGAPS: none\\nABSTAIN_REASON: none\\nUNUSED_HYPOTHESES: none\\nSUMMARY: Missing Hausdorff hypothesis.\\n```\\n'
    ;;
  *)
    printf '```autocrank-verdict\\nVERDICT: PASS\\nPROOF_AUDIT: PASS\\nCHECK_AUDIT: N/A\\nEXCERPT_COVERAGE: N/A\\nCRITICAL_ERRORS: none\\nGAPS: none\\nABSTAIN_REASON: none\\nUNUSED_HYPOTHESES: none\\nSUMMARY: Proof verified.\\n```\\n'
    ;;
esac
""",
                encoding="utf-8",
            )
            mock_cli.chmod(mock_cli.stat().st_mode | stat.S_IXUSR)
            drivers_toml = tmp_path / "drivers.toml"
            drivers_toml.write_text(
                f'[drivers.mock-ref]\nkind = "cli"\ncmd = ["{mock_cli}"]\nstdin_prompt = true\n',
                encoding="utf-8",
            )

            run_a = tmp_path / "run-a"
            run_b = tmp_path / "run-b"
            for out_dir in (run_a, run_b):
                res = subprocess.run(
                    [
                        sys.executable,
                        str(HARNESS_DIR / "run.py"),
                        "--corpus",
                        str(REPO_ROOT / "corpus"),
                        "--autocrank-bin",
                        str(autocrank_bin),
                        "--split",
                        "dev",
                        "--include-smoke",
                        "--k",
                        "1",
                        "--driver",
                        "mock-ref",
                        "--drivers-toml",
                        str(drivers_toml),
                        "--eval-mode",
                        "off",
                        "--out",
                        str(out_dir),
                    ],
                    capture_output=True,
                    text=True,
                    check=False,
                )
                self.assertEqual(res.returncode, 0, f"run.py failed:\n{res.stdout}\n{res.stderr}")
                summary = json.loads((out_dir / "summary.json").read_text(encoding="utf-8"))
                self.assertEqual(summary["items"], 3)
                self.assertEqual(summary["overall_majority"]["k"], 3)

            cmp_res = subprocess.run(
                [sys.executable, str(HARNESS_DIR / "compare.py"), str(run_a), str(run_b)],
                capture_output=True,
                text=True,
                check=False,
            )
            self.assertEqual(cmp_res.returncode, 0, f"compare.py failed:\n{cmp_res.stdout}\n{cmp_res.stderr}")
            self.assertIn("Matched items: 3", cmp_res.stdout)


if __name__ == "__main__":
    unittest.main()
