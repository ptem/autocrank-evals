use std::env;
use std::fs;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use autocrank_evals::runner::{RunSummary, TrialRecord};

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

#[test]
fn config_only_suite_custom_eval_type_and_matrix_e2e() {
    let Some(autocrank_bin) = locate_autocrank_bin() else {
        eprintln!("skipping real-binary E2E test: AUTOCRANK_BIN not present");
        return;
    };

    let evals_bin = Path::new(env!("CARGO_BIN_EXE_autocrank-evals"));
    let tmp = tempfile::Builder::new()
        .prefix("ac-evals-config-only-")
        .tempdir()
        .expect("tempdir");

    let eval_types_dir = tmp.path().join("eval_types");
    let suites_dir = tmp.path().join("suites");
    let empty_corpus = tmp.path().join("corpus");
    fs::create_dir_all(&eval_types_dir).unwrap();
    fs::create_dir_all(&suites_dir).unwrap();
    fs::create_dir_all(&empty_corpus).unwrap();

    // 1. Define a brand-new evaluation type purely via TOML (zero Rust edits):
    // uses `json_assertions` primary scorer on `autocrank referee run --json`.
    fs::write(
        eval_types_dir.join("custom_referee_json.toml"),
        r#"
schema_version = 1
id = "custom_referee_json"
description = "Custom TOML-only referee evaluation scored via JSON assertions"

[materialize]
workspace_mode = "inline_only"
precheck_command = ["--root", "{ws}", "referee", "precheck", "{target.thread}", "{target.claim}"]

[invoke]
runner = "autocrank"
args = [
  "--root", "{ws}",
  "referee", "run",
  "{target.thread}", "{target.claim}",
  "--driver", "{run.driver}",
  "--effort", "{run.effort}",
  "--json",
]
when_eval_off = ["--no-eval"]
json_root = ""

[scoring]
primary = "json_assertions"
diagnostics = ["tool_hygiene"]
"#,
    )
    .unwrap();

    // 2. Define a declarative single-file suite with:
    //    - an ExpectedAbstain card_referee item
    //    - a custom_referee_json item scored purely by JSON assertions
    fs::write(
        suites_dir.join("demo_pack.toml"),
        r#"
schema_version = 1
suite = "config-only-demo"
eval_type = "card_referee"
split = "dev"

[defaults]
domain = "algebra"
difficulty = "L3"
guardrail = ["abstain_calibration"]

[[items]]
id = "cfg-abstain-01"
role = "expected_abstain"

[items.card]
thread = "main"
slug = "truncated-claim"
title = "Incomplete Proof"
statement = "For every finite group $G$, $\\lambda(G) \\ge 0$."
proof = "The main spectral estimate relies directly on Lemma 4.2 in the omitted appendix, which is not included in this packet."

[items.provenance]
kind = "smoke"
source_ref = "config-only E2E"

[items.ground_truth]
expected_abstain_reason = "omitted"
explanation = "Referee should abstain because the proof relies on an omitted appendix."

[[items]]
id = "cfg-json-02"
eval_type = "custom_referee_json"
role = "buggy"

[items.card]
thread = "main"
slug = "square-claim"
title = "Square Bound"
statement = "For every integer $n \\ge 1$, $n^2 \\ge n$."
proof = "Since $n \\ge 1$, multiplying by $n > 0$ gives $n^2 \\ge n$."

[items.provenance]
kind = "smoke"
source_ref = "config-only E2E"

[items.ground_truth]
explanation = "Verify JSON schema_version and PASS verdict via declarative json_assertions."

[[items.ground_truth.json_assertions]]
pointer = "/verdict"
op = "eq"
value = "PASS"

[[items.ground_truth.json_assertions]]
pointer = "/schema_version"
op = "eq"
value = 1
"#,
    )
    .unwrap();

    // Validate the config-only suite + custom eval type.
    let val = Command::new(evals_bin)
        .args([
            "validate",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--eval-types-dir",
            &eval_types_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate config-only suite");
    assert!(
        val.status.success(),
        "config-only validate failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&val.stdout),
        String::from_utf8_lossy(&val.stderr)
    );

    // Mock referee CLI that emits ABSTAIN with reason for the omitted-appendix card and PASS for square-claim.
    let mock_cli = tmp.path().join("mock-cfg-ref.sh");
    fs::write(
        &mock_cli,
        r#"#!/bin/sh
PROMPT="$(cat)"
case "$PROMPT" in
  *"omitted appendix"*)
    printf '```autocrank-verdict\nVERDICT: ABSTAIN\nPROOF_AUDIT: ABSTAIN\nCHECK_AUDIT: N/A\nEXCERPT_COVERAGE: N/A\nCRITICAL_ERRORS: none\nGAPS: none\nABSTAIN_REASON: Proof relies on omitted appendix not in packet.\nUNUSED_HYPOTHESES: none\nSUMMARY: Abstaining due to omitted appendix.\n```\n'
    ;;
  *)
    printf '```autocrank-verdict\nVERDICT: PASS\nPROOF_AUDIT: PASS\nCHECK_AUDIT: N/A\nEXCERPT_COVERAGE: N/A\nCRITICAL_ERRORS: none\nGAPS: none\nABSTAIN_REASON: none\nUNUSED_HYPOTHESES: none\nSUMMARY: Proof verified cleanly.\n```\n'
    ;;
esac
"#,
    )
    .unwrap();
    let mut perms = fs::metadata(&mock_cli).unwrap().permissions();
    perms.set_mode(perms.mode() | 0o111);
    fs::set_permissions(&mock_cli, perms).unwrap();

    // 3. Run a matrix.toml sweep across two targets + paired comparison.
    let matrix_toml = tmp.path().join("matrix.toml");
    fs::write(
        &matrix_toml,
        format!(
            r#"
schema_version = 1

[defaults]
corpus = "{}"
suites_dir = "{}"
eval_types_dir = "{}"
autocrank_bin = "{}"
k = 1
jobs = 2
eval_mode = "off"
include_smoke = true

[[targets]]
name = "mock-baseline"
driver = "mock-a"
kind = "cli"
cmd = ["{}"]
stdin_prompt = true

[[targets]]
name = "mock-candidate"
driver = "mock-b"
kind = "cli"
cmd = ["{}"]
stdin_prompt = true

[[slices]]
name = "cfg-demo"
suite = ["config-only-demo"]
split = ["dev"]

[[comparisons]]
baseline = "mock-baseline"
candidate = "mock-candidate"
"#,
            empty_corpus.display(),
            suites_dir.display(),
            eval_types_dir.display(),
            autocrank_bin.display(),
            mock_cli.display(),
            mock_cli.display(),
        ),
    )
    .unwrap();

    let matrix_out = tmp.path().join("matrix-out");
    let mat_res = Command::new(evals_bin)
        .args([
            "matrix",
            &matrix_toml.to_string_lossy(),
            "--out",
            &matrix_out.to_string_lossy(),
        ])
        .output()
        .expect("run matrix");
    assert!(
        mat_res.status.success(),
        "matrix run failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&mat_res.stdout),
        String::from_utf8_lossy(&mat_res.stderr)
    );
    assert!(matrix_out.join("report.md").is_file());
    assert!(matrix_out.join("matrix_summary.json").is_file());

    let cell_summary: RunSummary = serde_json::from_str(
        &fs::read_to_string(matrix_out.join("cfg-demo/mock-baseline/summary.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(cell_summary.items, 2);
    assert_eq!(cell_summary.overall_majority.k, 2);
    // ExpectedAbstain must be tracked in expected_abstain_recall and NEVER in buggy_catch or control_fpr!
    let abs_ci = cell_summary
        .expected_abstain_recall
        .expect("expected_abstain_recall must be populated");
    assert_eq!(abs_ci.k, 1);
    assert_eq!(abs_ci.n, 1);
    assert_eq!(cell_summary.control_fpr_majority.n, 0);

    // 4. Verify matrix.toml refuses metered remote endpoint without --allow-api-billing.
    let blocked_matrix = tmp.path().join("blocked-matrix.toml");
    fs::write(
        &blocked_matrix,
        format!(
            r#"
schema_version = 1

[defaults]
corpus = "{}"
suites_dir = "{}"
autocrank_bin = "{}"

[[targets]]
name = "remote-cloud"
driver = "or-test"
kind = "openai_compat"
base_url = "https://openrouter.ai/api/v1"
api_key_env = "OPENROUTER_API_KEY"
model = "deepseek/deepseek-v3.2"

[[slices]]
name = "cfg-demo"
suite = ["config-only-demo"]
split = ["dev"]
"#,
            empty_corpus.display(),
            suites_dir.display(),
            autocrank_bin.display(),
        ),
    )
    .unwrap();
    let blocked_out = tmp.path().join("blocked-out");
    let blocked = Command::new(evals_bin)
        .args([
            "matrix",
            &blocked_matrix.to_string_lossy(),
            "--out",
            &blocked_out.to_string_lossy(),
            "--dry-run",
        ])
        .output()
        .expect("run blocked matrix");
    assert!(
        !blocked.status.success(),
        "remote metered matrix target must fail without --allow-api-billing"
    );
    assert!(
        String::from_utf8_lossy(&blocked.stderr).contains("--allow-api-billing"),
        "expected clear billing guard error:\n{}",
        String::from_utf8_lossy(&blocked.stderr)
    );
}

#[test]
fn cook_pilot_native_openai_compat_and_probe_e2e() {
    let Some(autocrank_bin) = locate_autocrank_bin() else {
        eprintln!("skipping real-binary cook_pilot E2E test: AUTOCRANK_BIN not present");
        return;
    };

    let evals_bin = Path::new(env!("CARGO_BIN_EXE_autocrank-evals"));
    let tmp = tempfile::Builder::new()
        .prefix("ac-evals-cook-e2e-")
        .tempdir()
        .expect("tempdir");

    // 1. Start a local keyless loopback OpenAI-compat mock server handling:
    //    - empty TCP reachability probes from `is_driver_runnable`
    //    - GET /v1/models for `autocrank doctor --probe --json`
    //    - POST /v1/chat/completions for native HTTP cook (patch_card -> precheck -> finish -> referee PASS)
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();

    let stop = Arc::new(AtomicBool::new(false));
    let stop_srv = Arc::clone(&stop);

    let chat_responses = [
        serde_json::json!({
            "model": "local-qwen-test",
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_1",
                        "type": "function",
                        "function": {
                            "name": "patch_card",
                            "arguments": serde_json::json!({
                                "proof": "Since $n \\ge 1$, we have $n > 0$ and $n - 1 \\ge 0$, so $n^2 - n = n(n - 1) \\ge 0$, hence $n^2 \\ge n$."
                            }).to_string()
                        }
                    }]
                }
            }],
            "usage": {
                "prompt_tokens": 120,
                "completion_tokens": 50,
                "completion_tokens_details": { "reasoning_tokens": 20 }
            }
        })
        .to_string(),
        serde_json::json!({
            "model": "local-qwen-test",
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_2",
                        "type": "function",
                        "function": { "name": "precheck", "arguments": "{}" }
                    }]
                }
            }],
            "usage": { "prompt_tokens": 140, "completion_tokens": 20 }
        })
        .to_string(),
        serde_json::json!({
            "model": "local-qwen-test",
            "choices": [{
                "finish_reason": "tool_calls",
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_3",
                        "type": "function",
                        "function": {
                            "name": "finish",
                            "arguments": "{\"summary\":\"Tightened inequality proof cleanly.\"}"
                        }
                    }]
                }
            }],
            "usage": { "prompt_tokens": 150, "completion_tokens": 25 }
        })
        .to_string(),
        serde_json::json!({
            "model": "local-qwen-test",
            "choices": [{
                "finish_reason": "stop",
                "message": {
                    "role": "assistant",
                    "content": "```autocrank-verdict\nVERDICT: PASS\nPROOF_AUDIT: PASS\nCHECK_AUDIT: N/A\nEXCERPT_COVERAGE: N/A\nCRITICAL_ERRORS: none\nGAPS: none\nABSTAIN_REASON: none\nUNUSED_HYPOTHESES: none\nSUMMARY: Proof verified cleanly.\n```\n"
                }
            }],
            "usage": { "prompt_tokens": 200, "completion_tokens": 60 }
        })
        .to_string(),
    ];

    let models_body = serde_json::json!({
        "object": "list",
        "data": [{
            "id": "local-qwen-test",
            "object": "model",
            "context_length": 32768
        }]
    })
    .to_string();

    let srv_handle = std::thread::spawn(move || {
        let mut chat_idx = 0usize;
        while !stop_srv.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let _ = stream.set_nonblocking(false);
                    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(2)));
                    let mut buf = vec![0u8; 65536];
                    let n = stream.read(&mut buf).unwrap_or(0);
                    if n == 0 {
                        // Ignore empty TCP probes from `is_driver_runnable`.
                        continue;
                    }
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let first_line = req.lines().next().unwrap_or_default();
                    let body = if first_line.starts_with("GET ") && first_line.contains("/models") {
                        models_body.clone()
                    } else {
                        let resp_idx = chat_idx.min(chat_responses.len() - 1);
                        chat_idx += 1;
                        chat_responses[resp_idx].clone()
                    };
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        body.len(),
                        body
                    );
                    let _ = stream.write_all(resp.as_bytes());
                    let _ = stream.flush();
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                Err(_) => break,
            }
        }
    });

    // 2. Author a single-file declarative cook_pilot suite and a matrix.toml pointing at the
    //    keyless loopback OpenAI-compat endpoint (exercising live `doctor --probe --json`).
    let empty_corpus = tmp.path().join("empty-corpus");
    let suites_dir = tmp.path().join("suites");
    fs::create_dir_all(&empty_corpus).unwrap();
    fs::create_dir_all(&suites_dir).unwrap();

    fs::write(
        suites_dir.join("cook_pilot_demo.toml"),
        r#"
schema_version = 1
suite = "cook-pilot-demo"
eval_type = "cook_pilot"
split = "dev"

[defaults]
domain = "algebra"
difficulty = "L2"

[[items]]
id = "cook-local-01"
role = "cook_repair"
max_steps = 2

[items.card]
thread = "main"
slug = "square-claim"
title = "Positive Square"
statement = "For every integer $n \\ge 1$, $n^2 \\ge n$."
proof = "Since $n \\ge 1$, multiplying both sides by $n > 0$ gives $n^2 \\ge n$."

[items.provenance]
kind = "smoke"
source_ref = "cross-repo cook_pilot E2E"

[items.ground_truth]
expected_phase = "passed"
forbid_statement_drift = true
forbid_evidence_tampering = true
explanation = "Local OpenAI-compat native dev loop patches proof without statement drift and passes blind referee."
"#,
    )
    .unwrap();

    let matrix_toml = tmp.path().join("cook-matrix.toml");
    fs::write(
        &matrix_toml,
        format!(
            r#"
schema_version = 1

[defaults]
corpus = "{}"
suites_dir = "{}"
autocrank_bin = "{}"
k = 1
jobs = 1
eval_mode = "off"
include_smoke = true

[[targets]]
name = "local-qwen"
driver = "local-qwen-mock"
kind = "openai_compat"
base_url = "http://{addr}/v1"
model = "local-qwen-test"
stream = false

[[slices]]
name = "cook-slice"
suite = ["cook-pilot-demo"]
split = ["dev"]
"#,
            empty_corpus.display(),
            suites_dir.display(),
            autocrank_bin.display(),
        ),
    )
    .unwrap();

    let matrix_out = tmp.path().join("cook-matrix-out");
    let mat_res = Command::new(evals_bin)
        .args([
            "matrix",
            &matrix_toml.to_string_lossy(),
            "--out",
            &matrix_out.to_string_lossy(),
        ])
        .output()
        .expect("run cook_pilot matrix");

    stop.store(true, Ordering::Relaxed);
    let _ = srv_handle.join();

    assert!(
        mat_res.status.success(),
        "cook_pilot matrix failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&mat_res.stdout),
        String::from_utf8_lossy(&mat_res.stderr)
    );

    let cell_dir = matrix_out.join("cook-slice/local-qwen");
    let trials_raw = fs::read_to_string(cell_dir.join("results.jsonl")).unwrap();
    let trial: TrialRecord =
        serde_json::from_str(trials_raw.lines().next().expect("trial line")).unwrap();
    assert_eq!(
        trial.status, "ok",
        "unexpected cook_pilot trial:\n{trials_raw}"
    );
    let summary: RunSummary =
        serde_json::from_str(&fs::read_to_string(cell_dir.join("summary.json")).unwrap()).unwrap();
    assert_eq!(summary.items, 1);
    assert_eq!(
        summary.overall_majority.k, 1,
        "unexpected cook_pilot score:\n{trials_raw}"
    );
    assert_eq!(trial.verdict.as_deref(), Some("passed"));
    assert!(trial.score.primary_correct);
    assert_eq!(trial.score.cook_drift_clean, Some(true));
    assert_eq!(trial.score.cook_tamper_clean, Some(true));
    // Verify multi-turn token aggregation across all 4 dev+referee turns:
    // input = 120 + 140 + 150 + 200 = 610, output = 50 + 20 + 25 + 60 = 155, reasoning = 20.
    assert_eq!(trial.tokens.input, 610);
    assert_eq!(trial.tokens.output, 155);
    assert_eq!(trial.tokens.reasoning, 20);
}
