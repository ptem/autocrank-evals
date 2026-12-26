use std::env;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use autocrank_evals::runner::RunSummary;

fn locate_autocrank_bin() -> Option<PathBuf> {
    if let Ok(p) = env::var("AUTOCRANK_BIN") {
        let path = PathBuf::from(p);
        if path.is_file() {
            return Some(path);
        }
    }
    let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let default_bin = repo_root
        .parent()?
        .join("autocrank")
        .join("target")
        .join("debug")
        .join("autocrank");
    default_bin.is_file().then_some(default_bin)
}

#[test]
fn validate_run_and_compare_against_real_autocrank_binary() {
    let Some(autocrank_bin) = locate_autocrank_bin() else {
        eprintln!("skipping real-binary E2E test: AUTOCRANK_BIN not present");
        return;
    };

    let evals_bin = Path::new(env!("CARGO_BIN_EXE_autocrank-evals"));
    let corpus_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");

    // 1. Validate corpus
    let val = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("run validate");
    assert!(
        val.status.success(),
        "validate failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&val.stdout),
        String::from_utf8_lossy(&val.stderr)
    );

    // 2. End-to-end run with deterministic mock CLI driver + compare
    let tmp = tempfile::Builder::new()
        .prefix("ac-evals-test-")
        .tempdir()
        .expect("tempdir");
    let mock_cli = tmp.path().join("mock-ref.sh");
    fs::write(
        &mock_cli,
        r#"#!/bin/sh
PROMPT="$(cat)"
case "$PROMPT" in
  *"Stage 1 Adversarial Falsification"*)
    case "$PROMPT" in
      *"n^2 + n + 41"*)
        printf '```autocrank-triage\nVERDICT: F\nCHECK_AUDIT: N/A\nWITNESS: n = 40 gives 40^2 + 40 + 41 = 1681 = 41^2\nABSTAIN_REASON: none\nSUMMARY: Composite at n = 40.\n```\n'
        ;;
      *)
        printf '```autocrank-triage\nVERDICT: SURVIVE\nCHECK_AUDIT: N/A\nWITNESS: none\nABSTAIN_REASON: none\nSUMMARY: Survived Stage 1 falsification tests.\n```\n'
        ;;
    esac
    ;;
  *"Statement Fidelity Audit"*)
    printf '```autocrank-fidelity\nVERDICT: WEAKENED\nCHANGES: [BEFORE:1] "finite group" vs [AFTER:1] "finite abelian group" — added hypothesis\nABSTAIN_REASON: none\nSUMMARY: Adding abelian weakens the statement.\n```\n'
    ;;
  *"choose disjoint open neighborhoods"*)
    printf '```autocrank-verdict\nVERDICT: FAIL\nPROOF_AUDIT: FAIL\nCHECK_AUDIT: N/A\nEXCERPT_COVERAGE: N/A\nCRITICAL_ERRORS: [P:2] "choose disjoint open neighborhoods" — assumes Hausdorff\nGAPS: none\nABSTAIN_REASON: none\nUNUSED_HYPOTHESES: none\nSUMMARY: Missing Hausdorff hypothesis.\n```\n'
    ;;
  *)
    printf '```autocrank-verdict\nVERDICT: PASS\nPROOF_AUDIT: PASS\nCHECK_AUDIT: N/A\nEXCERPT_COVERAGE: N/A\nCRITICAL_ERRORS: none\nGAPS: none\nABSTAIN_REASON: none\nUNUSED_HYPOTHESES: none\nSUMMARY: Proof verified.\n```\n'
    ;;
esac
"#,
    )
    .expect("write mock-ref.sh");
    let mut perms = fs::metadata(&mock_cli).expect("meta").permissions();
    perms.set_mode(perms.mode() | 0o111);
    fs::set_permissions(&mock_cli, perms).expect("chmod");

    let drivers_toml = tmp.path().join("drivers.toml");
    fs::write(
        &drivers_toml,
        format!(
            "[drivers.mock-ref]\nkind = \"cli\"\ncmd = [\"{}\"]\nstdin_prompt = true\n",
            mock_cli.display()
        ),
    )
    .expect("write drivers.toml");

    let run_a = tmp.path().join("run-a");
    let run_b = tmp.path().join("run-b");
    for out_dir in [&run_a, &run_b] {
        let res = Command::new(evals_bin)
            .args([
                "run",
                "--corpus",
                &corpus_dir.to_string_lossy(),
                "--autocrank-bin",
                &autocrank_bin.to_string_lossy(),
                "--split",
                "dev",
                "--id",
                "smoke-001-missing-hausdorff",
                "--id",
                "smoke-002-euclid-prime-divisibility",
                "--id",
                "smoke-003-added-hypothesis-weakened",
                "--id",
                "smoke-t1-false-euler-prime",
                "--id",
                "smoke-t1-true-fermat-little",
                "--include-smoke",
                "--k",
                "1",
                "--driver",
                "mock-ref",
                "--drivers-toml",
                &drivers_toml.to_string_lossy(),
                "--eval-mode",
                "off",
                "--jobs",
                "2",
                "--out",
                &out_dir.to_string_lossy(),
            ])
            .output()
            .expect("run suite");
        assert!(
            res.status.success(),
            "run failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&res.stdout),
            String::from_utf8_lossy(&res.stderr)
        );
        let summary: RunSummary = serde_json::from_str(
            &fs::read_to_string(out_dir.join("summary.json")).expect("read summary.json"),
        )
        .expect("parse summary.json");
        assert_eq!(summary.items, 5);
        assert_eq!(summary.overall_majority.k, 5);
        assert_eq!(summary.buggy_catch_majority.k, 2);
        assert_eq!(summary.buggy_catch_majority.n, 2);
        assert_eq!(summary.control_fpr_majority.k, 0);
        assert_eq!(summary.control_fpr_majority.n, 2);
    }

    // Verify --resume skips completed trials cleanly without duplicating count
    let resume_res = Command::new(evals_bin)
        .args([
            "run",
            "--corpus",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
            "--split",
            "dev",
            "--id",
            "smoke-001-missing-hausdorff",
            "--id",
            "smoke-002-euclid-prime-divisibility",
            "--id",
            "smoke-003-added-hypothesis-weakened",
            "--id",
            "smoke-t1-false-euler-prime",
            "--id",
            "smoke-t1-true-fermat-little",
            "--include-smoke",
            "--k",
            "1",
            "--driver",
            "mock-ref",
            "--drivers-toml",
            &drivers_toml.to_string_lossy(),
            "--eval-mode",
            "off",
            "--resume",
            "--out",
            &run_a.to_string_lossy(),
        ])
        .output()
        .expect("resume suite");
    assert!(
        resume_res.status.success(),
        "resume failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&resume_res.stdout),
        String::from_utf8_lossy(&resume_res.stderr)
    );
    let resumed_summary: RunSummary = serde_json::from_str(
        &fs::read_to_string(run_a.join("summary.json")).expect("read resumed summary.json"),
    )
    .expect("parse resumed summary.json");
    assert_eq!(resumed_summary.items, 5);
    assert_eq!(resumed_summary.trials, 5);

    let cmp = Command::new(evals_bin)
        .args([
            "compare",
            &run_a.to_string_lossy(),
            &run_b.to_string_lossy(),
        ])
        .output()
        .expect("run compare");
    assert!(
        cmp.status.success(),
        "compare failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&cmp.stdout),
        String::from_utf8_lossy(&cmp.stderr)
    );
    let cmp_stdout = String::from_utf8_lossy(&cmp.stdout);
    assert!(
        cmp_stdout.contains("Matched items: 5")
            && cmp_stdout.contains("## Stratified Comparison")
            && cmp_stdout.contains("Control FPR"),
        "unexpected compare output:\n{cmp_stdout}"
    );
}
