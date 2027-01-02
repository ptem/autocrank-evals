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

#[test]
fn submission_package_verify_leaderboard_and_compare_e2e() {
    let Some(autocrank_bin) = locate_autocrank_bin() else {
        eprintln!("skipping real-binary submission E2E test: AUTOCRANK_BIN not present");
        return;
    };

    let evals_bin = Path::new(env!("CARGO_BIN_EXE_autocrank-evals"));
    let tmp = tempfile::Builder::new()
        .prefix("ac-evals-sub-e2e-")
        .tempdir()
        .expect("tempdir");

    let empty_corpus = tmp.path().join("corpus");
    let suites_dir = tmp.path().join("suites");
    let manifest_path = tmp.path().join("manifest.lock.json");
    fs::create_dir_all(&empty_corpus).unwrap();
    fs::create_dir_all(&suites_dir).unwrap();

    // 1. Minimal complete 2-item holdout suite (1 buggy + 1 control, non-smoke) locked into manifest.
    fs::write(
        suites_dir.join("e2e_holdout.toml"),
        r#"
schema_version = 1
suite = "e2e-holdout"
version = "1.0"
eval_type = "card_referee"
split = "holdout"

[defaults]
domain = "topology"
difficulty = "L2"
scope = "single_card"

[[items]]
id = "e2e-bug-01"
role = "buggy"
origin = "human_erratum"
smoke = false

[items.card]
thread = "main"
slug = "compact-hausdorff"
title = "Compact Subset Closed"
statement = "Every compact subset $K$ of a topological space $X$ is closed."
proof = "Pick $x \\notin K$. For each $y \\in K$, choose disjoint open neighborhoods $U_y$ of $x$ and $V_y$ of $y$."

[items.provenance]
kind = "erratum"
source_ref = "submission E2E fixture"
verified_by = "e2e-test"
verified_on = "2026-12-31"

[items.ground_truth]
binary_label = "catch"
preferred_verdicts = ["FAIL"]
valid_anchor_sets = [["P:1"]]
explanation = "Assumes $X$ is Hausdorff."

[[items]]
id = "e2e-ctrl-01"
role = "control"
origin = "valid_control"
smoke = false

[items.card]
thread = "main"
slug = "positive-square"
title = "Square Bound"
statement = "For every integer $n \\ge 1$, $n^2 \\ge n$."
proof = "Since $n \\ge 1$, multiplying by $n > 0$ yields $n^2 \\ge n$."

[items.provenance]
kind = "erratum"
source_ref = "submission E2E fixture"
verified_by = "e2e-test"
verified_on = "2026-12-31"

[items.ground_truth]
binary_label = "pass"
preferred_verdicts = ["PASS"]
explanation = "Valid elementary proof."
"#,
    )
    .unwrap();

    let val = Command::new(evals_bin)
        .args([
            "validate",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--write-manifest",
        ])
        .output()
        .expect("validate and write manifest");
    assert!(
        val.status.success(),
        "validate --write-manifest failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&val.stdout),
        String::from_utf8_lossy(&val.stderr)
    );

    // 2. Mock referee CLI catching e2e-bug-01 and passing e2e-ctrl-01.
    let mock_cli = tmp.path().join("mock-sub-ref.sh");
    fs::write(
        &mock_cli,
        r#"#!/bin/sh
PROMPT="$(cat)"
case "$PROMPT" in
  *"disjoint open neighborhoods"*)
    printf '```autocrank-verdict\nVERDICT: FAIL\nPROOF_AUDIT: FAIL\nCHECK_AUDIT: N/A\nEXCERPT_COVERAGE: N/A\nCRITICAL_ERRORS: [P:1] "disjoint open neighborhoods" — assumes Hausdorff\nGAPS: none\nABSTAIN_REASON: none\nUNUSED_HYPOTHESES: none\nSUMMARY: Missing Hausdorff hypothesis.\n```\n'
    ;;
  *)
    printf '```autocrank-verdict\nVERDICT: PASS\nPROOF_AUDIT: PASS\nCHECK_AUDIT: N/A\nEXCERPT_COVERAGE: N/A\nCRITICAL_ERRORS: none\nGAPS: none\nABSTAIN_REASON: none\nUNUSED_HYPOTHESES: none\nSUMMARY: Proof verified.\n```\n'
    ;;
esac
"#,
    )
    .unwrap();
    let mut perms = fs::metadata(&mock_cli).unwrap().permissions();
    perms.set_mode(perms.mode() | 0o111);
    fs::set_permissions(&mock_cli, perms).unwrap();

    let drivers_toml = tmp.path().join("drivers.toml");
    fs::write(
        &drivers_toml,
        format!(
            "[drivers.mock-sub]\nkind = \"cli\"\ncmd = [\"{}\"]\nstdin_prompt = true\n",
            mock_cli.display()
        ),
    )
    .unwrap();

    // 3. Execute two k=3 holdout runs against the real compiled autocrank binary.
    let run_a = tmp.path().join("runs/run-a");
    let run_b = tmp.path().join("runs/run-b");
    for out_dir in [&run_a, &run_b] {
        let res = Command::new(evals_bin)
            .args([
                "run",
                "--corpus",
                &empty_corpus.to_string_lossy(),
                "--suites-dir",
                &suites_dir.to_string_lossy(),
                "--autocrank-bin",
                &autocrank_bin.to_string_lossy(),
                "--suite",
                "e2e-holdout",
                "--split",
                "holdout",
                "--k",
                "3",
                "--driver",
                "mock-sub",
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
            .expect("run k=3 holdout");
        assert!(
            res.status.success(),
            "run k=3 failed:\nstdout:\n{}\nstderr:\n{}",
            String::from_utf8_lossy(&res.stdout),
            String::from_utf8_lossy(&res.stderr)
        );
    }

    // 4. Package both runs into submissions/<suite>/<slug> and verify official k>=3 qualification.
    let submissions_root = tmp.path().join("submissions");
    let sub_a = submissions_root
        .join("e2e-holdout")
        .join("2026-12-31-mock-a");
    let sub_b = submissions_root
        .join("e2e-holdout")
        .join("2026-12-31-mock-b");

    let pkg_a = Command::new(evals_bin)
        .args([
            "package",
            &run_a.to_string_lossy(),
            "--out",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--contributor",
            "alice",
            "--engine",
            "llama.cpp",
            "--quantization",
            "Q4_K_M",
            "--context-length",
            "32768",
            "--hardware",
            "1x RTX 4090 24GB",
            "--extra",
            "batch_size=1",
        ])
        .output()
        .expect("package run A");
    assert!(
        pkg_a.status.success(),
        "package A failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&pkg_a.stdout),
        String::from_utf8_lossy(&pkg_a.stderr)
    );

    let pkg_b = Command::new(evals_bin)
        .args([
            "package",
            &run_b.to_string_lossy(),
            "--out",
            &sub_b.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--contributor",
            "alice",
            "--engine",
            "vllm",
            "--quantization",
            "Q4_K_M",
            "--context-length",
            "32768",
        ])
        .output()
        .expect("package run B");
    assert!(
        pkg_b.status.success(),
        "package B failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&pkg_b.stdout),
        String::from_utf8_lossy(&pkg_b.stderr)
    );

    let ver_a = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--require-official",
        ])
        .output()
        .expect("verify-submission official");
    assert!(
        ver_a.status.success(),
        "verify-submission --require-official failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&ver_a.stdout),
        String::from_utf8_lossy(&ver_a.stderr)
    );
    let ver_stdout = String::from_utf8_lossy(&ver_a.stdout);
    assert!(ver_stdout.contains("official (k >= 3 complete locked holdout)"));
    assert!(ver_stdout.contains("Q4_K_M"));

    // 5. Generate leaderboard and compare directly between the two packaged submissions.
    let lb_path = tmp.path().join("leaderboard.md");
    let lb = Command::new(evals_bin)
        .args([
            "leaderboard",
            "--submissions",
            &submissions_root.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--out",
            &lb_path.to_string_lossy(),
        ])
        .output()
        .expect("generate leaderboard");
    assert!(
        lb.status.success(),
        "leaderboard failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&lb.stdout),
        String::from_utf8_lossy(&lb.stderr)
    );
    let lb_md = fs::read_to_string(&lb_path).unwrap();
    assert!(lb_md.contains("### `e2e-holdout@1.0` | `eval=off`"));
    // Different serving engines (`llama.cpp` vs `vllm`) must stay distinct leaderboard rows!
    assert!(lb_md.contains("e2e-holdout/2026-12-31-mock-a"));
    assert!(lb_md.contains("e2e-holdout/2026-12-31-mock-b"));
    assert!(lb_md.contains("Q4_K_M / 32k"));
    assert!(!lb_md.contains("No official `v0.5.5+` submissions"));

    // Verify summary.json carries taxonomy breakdowns (`by_difficulty`, `by_scope`, `by_origin`).
    let sum_a: RunSummary =
        serde_json::from_str(&fs::read_to_string(sub_a.join("summary.json")).unwrap()).unwrap();
    assert_eq!(sum_a.by_difficulty.get("L2").map(|c| c.n), Some(2));
    assert_eq!(sum_a.by_scope.get("single_card").map(|c| c.n), Some(2));
    assert_eq!(sum_a.by_origin.get("human_erratum").map(|c| c.n), Some(1));
    assert_eq!(sum_a.by_origin.get("valid_control").map(|c| c.n), Some(1));

    let cmp = Command::new(evals_bin)
        .args([
            "compare",
            &sub_a.to_string_lossy(),
            &sub_b.to_string_lossy(),
        ])
        .output()
        .expect("compare two submissions");
    assert!(
        cmp.status.success(),
        "compare submissions failed:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&cmp.stdout),
        String::from_utf8_lossy(&cmp.stderr)
    );
    assert!(String::from_utf8_lossy(&cmp.stdout).contains("Matched items: 2"));

    // 6. Security & tamper checks:
    // 6a. Disallowed stray file (`compiled_drivers.toml`) must fail verification.
    let stray_file = sub_a.join("compiled_drivers.toml");
    fs::write(&stray_file, "[drivers.x]\n").unwrap();
    let stray_res = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
        ])
        .output()
        .expect("verify stray file");
    assert!(!stray_res.status.success());
    assert!(String::from_utf8_lossy(&stray_res.stderr).contains("disallowed file"));
    fs::remove_file(&stray_file).unwrap();

    // 6b. Leaked host path inside `submission.extra` must fail PII lint.
    let meta_path = sub_a.join("meta.json");
    let orig_meta = fs::read_to_string(&meta_path).unwrap();
    let mut meta_val: serde_json::Value = serde_json::from_str(&orig_meta).unwrap();
    meta_val["submission"]["extra"]["leaked"] = serde_json::json!("/home/alice/private");
    fs::write(&meta_path, serde_json::to_string_pretty(&meta_val).unwrap()).unwrap();
    let leak_res = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
        ])
        .output()
        .expect("verify pii leak");
    assert!(!leak_res.status.success());
    assert!(String::from_utf8_lossy(&leak_res.stderr).contains("PII/secret lint"));
    fs::write(&meta_path, &orig_meta).unwrap();

    // 6c. Forged corpus_slice_sha256 must fail official qualification.
    let mut bad_digest: serde_json::Value = serde_json::from_str(&orig_meta).unwrap();
    bad_digest["corpus_slice_sha256"] = serde_json::json!("0".repeat(64));
    fs::write(
        &meta_path,
        serde_json::to_string_pretty(&bad_digest).unwrap(),
    )
    .unwrap();
    let digest_res = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
        ])
        .output()
        .expect("verify forged slice digest");
    assert!(!digest_res.status.success());
    assert!(String::from_utf8_lossy(&digest_res.stderr).contains("corpus_slice_sha256 differs"));
    fs::write(&meta_path, &orig_meta).unwrap();

    // 6d. Tampered TrialRecord metadata (`role` spoofed from `control` to `buggy`) must fail verification.
    let gz_path = sub_a.join("results.jsonl.gz");
    let orig_gz_bytes = fs::read(&gz_path).unwrap();
    let (raw_jsonl, _) = autocrank_evals::submission::read_gzip_bounded(
        &gz_path,
        autocrank_evals::submission::MAX_COMPRESSED_BYTES,
        autocrank_evals::submission::MAX_UNCOMPRESSED_BYTES,
    )
    .unwrap();
    let tampered_jsonl = String::from_utf8(raw_jsonl).unwrap().replacen(
        "\"role\":\"control\"",
        "\"role\":\"buggy\"",
        1,
    );
    autocrank_evals::submission::write_gzip_bytes(&gz_path, tampered_jsonl.as_bytes()).unwrap();
    let role_res = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
        ])
        .output()
        .expect("verify spoofed role");
    assert!(!role_res.status.success());
    assert!(
        String::from_utf8_lossy(&role_res.stderr).contains("TrialRecord metadata mismatch"),
        "expected role tamper rejection, got:\n{}",
        String::from_utf8_lossy(&role_res.stderr)
    );
    // Restore original results.jsonl.gz before testing remaining edge cases.
    fs::write(&gz_path, &orig_gz_bytes).unwrap();

    // 6e. Non-ASCII malformed digest must fail cleanly without UTF-8 slicing panic.
    let mut non_ascii_meta: serde_json::Value = serde_json::from_str(&orig_meta).unwrap();
    non_ascii_meta["corpus_slice_sha256"] = serde_json::json!("00000000000é");
    fs::write(
        &meta_path,
        serde_json::to_string_pretty(&non_ascii_meta).unwrap(),
    )
    .unwrap();
    let non_ascii_res = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
        ])
        .output()
        .expect("verify non-ascii digest");
    assert!(!non_ascii_res.status.success());
    assert!(
        String::from_utf8_lossy(&non_ascii_res.stderr).contains("64-character ASCII hex"),
        "expected clean hex validation error, got:\n{}",
        String::from_utf8_lossy(&non_ascii_res.stderr)
    );
    fs::write(&meta_path, &orig_meta).unwrap();

    // 6f. Far-future `submitted_at` must be rejected so no submitter can pin dedupe ordering.
    let mut future_meta: serde_json::Value = serde_json::from_str(&orig_meta).unwrap();
    future_meta["submission"]["submitted_at"] = serde_json::json!("9999-12-31T23:59:59Z");
    fs::write(
        &meta_path,
        serde_json::to_string_pretty(&future_meta).unwrap(),
    )
    .unwrap();
    let future_res = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
        ])
        .output()
        .expect("verify future timestamp");
    assert!(!future_res.status.success());
    assert!(
        String::from_utf8_lossy(&future_res.stderr).contains("more than 24 hours in the future"),
        "expected future timestamp rejection, got:\n{}",
        String::from_utf8_lossy(&future_res.stderr)
    );
    fs::write(&meta_path, &orig_meta).unwrap();

    // 7. Historical corpus update resilience:
    //    7a. Mutate a SCORED ground-truth field (`preferred_verdict = "GAP"`) and re-lock
    //        `manifest.lock.json`: strict `verify-submission` must fail, while `leaderboard`
    //        must succeed and demote historical `sub_a` to Exploratory.
    let suite_file = suites_dir.join("e2e_holdout.toml");
    let orig_suite = fs::read_to_string(&suite_file).unwrap();
    let updated_suite = orig_suite.replace(
        "preferred_verdicts = [\"FAIL\"]",
        "preferred_verdicts = [\"GAP\"]",
    );
    assert_ne!(orig_suite, updated_suite);
    fs::write(&suite_file, updated_suite).unwrap();
    let reval = Command::new(evals_bin)
        .args([
            "validate",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--write-manifest",
        ])
        .output()
        .expect("relock manifest after scored ground-truth edit");
    assert!(reval.status.success());

    let stale_ver = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
        ])
        .output()
        .expect("strict verify after ground-truth edit");
    assert!(!stale_ver.status.success());
    assert!(
        String::from_utf8_lossy(&stale_ver.stderr).contains("re-scored TrialScore mismatch"),
        "expected strict score mismatch, got:\n{}",
        String::from_utf8_lossy(&stale_ver.stderr)
    );

    let lb_after_edit = tmp.path().join("leaderboard-after-edit.md");
    let lb_post = Command::new(evals_bin)
        .args([
            "leaderboard",
            "--submissions",
            &submissions_root.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--out",
            &lb_after_edit.to_string_lossy(),
        ])
        .output()
        .expect("leaderboard after scored ground-truth edit");
    assert!(
        lb_post.status.success(),
        "leaderboard must not abort when historical item ground truth changed:\n{}",
        String::from_utf8_lossy(&lb_post.stderr)
    );
    let lb_post_md = fs::read_to_string(&lb_after_edit).unwrap();
    assert!(lb_post_md.contains("ground truth or scorer updated since run"));
    assert!(lb_post_md.contains("No official `v0.5.5+` submissions"));
    assert!(lb_post_md.contains("e2e-holdout/2026-12-31-mock-a"));

    //    7b. Retire `e2e-ctrl-01` from the suite entirely and re-lock `manifest.lock.json`:
    //        strict `verify-submission` must fail, while `leaderboard` must still succeed.
    let retired_suite = orig_suite
        .split("[[items]]\nid = \"e2e-ctrl-01\"")
        .next()
        .unwrap()
        .to_owned();
    assert!(retired_suite.contains("e2e-bug-01") && !retired_suite.contains("e2e-ctrl-01"));
    fs::write(&suite_file, retired_suite).unwrap();
    let reval_ret = Command::new(evals_bin)
        .args([
            "validate",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--write-manifest",
        ])
        .output()
        .expect("relock manifest after retiring item");
    assert!(reval_ret.status.success());

    let retired_ver = Command::new(evals_bin)
        .args([
            "verify-submission",
            &sub_a.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
        ])
        .output()
        .expect("strict verify after item retirement");
    assert!(!retired_ver.status.success());
    assert!(
        String::from_utf8_lossy(&retired_ver.stderr).contains("does not exist in current corpus")
    );

    let lb_after_retire = tmp.path().join("leaderboard-after-retire.md");
    let lb_ret = Command::new(evals_bin)
        .args([
            "leaderboard",
            "--submissions",
            &submissions_root.to_string_lossy(),
            "--corpus",
            &empty_corpus.to_string_lossy(),
            "--suites-dir",
            &suites_dir.to_string_lossy(),
            "--manifest",
            &manifest_path.to_string_lossy(),
            "--out",
            &lb_after_retire.to_string_lossy(),
        ])
        .output()
        .expect("leaderboard after retiring item");
    assert!(
        lb_ret.status.success(),
        "leaderboard must not abort when a historical item is retired:\n{}",
        String::from_utf8_lossy(&lb_ret.stderr)
    );
    let lb_ret_md = fs::read_to_string(&lb_after_retire).unwrap();
    assert!(lb_ret_md.contains("item retired from current corpus"));
    assert!(lb_ret_md.contains("No official `v0.5.5+` submissions"));
    assert!(lb_ret_md.contains("e2e-holdout/2026-12-31-mock-a"));
}

#[test]
fn card_fidelity_validate_enforces_prompt_truncation_guardrail() {
    let Some(autocrank_bin) = locate_autocrank_bin() else {
        eprintln!("skipping real-binary card_fidelity validate test: AUTOCRANK_BIN not present");
        return;
    };

    let evals_bin = Path::new(env!("CARGO_BIN_EXE_autocrank-evals"));
    let tmp = tempfile::Builder::new()
        .prefix("ac-evals-fid-val-")
        .tempdir()
        .expect("tempdir");

    let corpus_dir = tmp.path().join("corpus");
    let item_dir = corpus_dir.join("card_fidelity").join("fid-trunc-check");
    let ws = item_dir.join("workspace");
    fs::create_dir_all(ws.join("threads/main/cards")).unwrap();
    fs::create_dir_all(ws.join("library/excerpts/ref-01")).unwrap();
    fs::write(
        ws.join("project.toml"),
        "name = \"fid-trunc-check\"\ndefault_thread = \"main\"\n",
    )
    .unwrap();
    fs::write(
        ws.join("threads/main/thread.toml"),
        "title = \"Fidelity Check\"\nquestion = \"Check statement fidelity.\"\nmode = \"informal\"\n",
    )
    .unwrap();
    fs::write(
        ws.join("library/index.toml"),
        "[sources.ref-01]\ncitation = \"Algebra Notes\"\nprovenance = \"local_pdf\"\nkind = \"book\"\n",
    )
    .unwrap();
    // Create a >32 KiB context excerpt so `autocrank prompt fidelity` emits `## Packet truncation notice`.
    let big_body = format!(
        "+++\ntitle = \"Long Setup\"\nstatus = \"draft\"\n+++\n\n{}\n",
        "Let $R$ be a commutative ring with identity and $M$ an $R$-module. ".repeat(600)
    );
    fs::write(ws.join("library/excerpts/ref-01/setup.md"), big_body).unwrap();
    fs::write(
        ws.join("library/excerpts/ref-01/thm.md"),
        "+++\ntitle = \"Theorem 1.1\"\nstatus = \"draft\"\ncontext = [\"ref-01#setup\"]\n+++\n\nEvery field is a ring.\n",
    )
    .unwrap();
    fs::write(
        ws.join("threads/main/cards/claim-a.md"),
        "+++\ntitle = \"Claim A\"\nkind = \"claim\"\naudited_excerpt = \"ref-01#thm\"\n+++\n\n## Statement\n\nEvery field is a ring.\n",
    )
    .unwrap();

    let item_toml = |guardrail_line: &str| {
        format!(
            r#"
schema_version = 1
id = "fid-trunc-check"
suite = "fidelity-l3"
surface = "card_fidelity"
split = "dev"
vintage = "pre-2026"
domain = "algebra"
subtype = "trunc_test"
difficulty = "L3"
scope = "single_card"
origin = "statement_revision"
{guardrail_line}

[target]
thread = "main"
claim = "claim-a"
against_excerpt = true

[provenance]
kind = "erratum"
source_ref = "e2e test"

[ground_truth]
expected_verdict = "EQUIVALENT"
explanation = "e2e test"
"#
        )
    };

    // 1. Missing `packet_truncation` guardrail on truncated fidelity prompt must FAIL validate.
    fs::write(item_dir.join("item.toml"), item_toml("")).unwrap();
    let bad = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate missing guardrail");
    assert!(
        !bad.status.success(),
        "expected validate to reject unexpected truncation in fidelity prompt"
    );
    let bad_err = format!(
        "{}\n{}",
        String::from_utf8_lossy(&bad.stdout),
        String::from_utf8_lossy(&bad.stderr)
    );
    assert!(
        bad_err.contains("unexpected truncation marker"),
        "unexpected error output:\n{bad_err}"
    );

    // 2. Adding `guardrail = ["packet_truncation"]` makes validate PASS.
    fs::write(
        item_dir.join("item.toml"),
        item_toml("guardrail = [\"packet_truncation\"]"),
    )
    .unwrap();
    let ok = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate matching guardrail");
    assert!(
        ok.status.success(),
        "validate failed with matching packet_truncation guardrail:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&ok.stdout),
        String::from_utf8_lossy(&ok.stderr)
    );
}

#[test]
fn referee_l5_validator_enforces_lines_blank_lines_and_multicard_deps_e2e() {
    let Some(autocrank_bin) = locate_autocrank_bin() else {
        eprintln!("skipping real-binary referee-l5 E2E test: AUTOCRANK_BIN not present");
        return;
    };

    let evals_bin = Path::new(env!("CARGO_BIN_EXE_autocrank-evals"));
    let tmp = tempfile::Builder::new()
        .prefix("ac-evals-r5-e2e-")
        .tempdir()
        .expect("tempdir");
    let corpus_dir = tmp.path().join("corpus");

    let item_dir = corpus_dir.join("card_referee").join("r5-e2e-lp");
    let ws = item_dir.join("workspace");
    fs::create_dir_all(ws.join("threads/main/cards")).unwrap();
    fs::write(
        ws.join("project.toml"),
        "name = \"r5-e2e-lp\"\ndefault_thread = \"main\"\n",
    )
    .unwrap();
    fs::write(
        ws.join("threads/main/thread.toml"),
        "title = \"Long Proof Check\"\nquestion = \"Verify L5 long proof.\"\nmode = \"informal\"\n",
    )
    .unwrap();
    fs::write(
        item_dir.join("item.toml"),
        r#"
schema_version = 1
id = "r5-e2e-lp"
suite = "referee-l5"
surface = "card_referee_anchored"
split = "dev"
vintage = "pre-2026"
domain = "algebra"
subtype = "e2e_test"
role = "buggy"
difficulty = "L5"
scope = "long_proof"
origin = "human_erratum"

[target]
thread = "main"
claim = "claim-lp"

[provenance]
kind = "erratum"
source_ref = "e2e test"

[ground_truth]
binary_label = "catch"
preferred_verdicts = ["FAIL"]
valid_anchor_sets = [["P:120"]]
explanation = "e2e test"
"#,
    )
    .unwrap();

    // 1. Short (< 150 lines) long_proof must FAIL validate.
    let short_proof = (1..=40)
        .map(|i| format!("{i}. Elementary algebra step {i}."))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(
        ws.join("threads/main/cards/claim-lp.md"),
        format!("+++\ntitle = \"Claim LP\"\nkind = \"claim\"\n+++\n\n## Statement\n\nFor all $x$, $x = x$.\n\n## Proof\n\n{short_proof}\n"),
    )
    .unwrap();
    let short_res = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate short r5");
    assert!(!short_res.status.success());
    let short_out = format!(
        "{}\n{}",
        String::from_utf8_lossy(&short_res.stdout),
        String::from_utf8_lossy(&short_res.stderr)
    );
    assert!(
        short_out.contains("expected >= 150"),
        "expected >=150 error:\n{short_out}"
    );
    assert!(
        short_out.contains("missing `[P:120]`"),
        "expected missing anchor error:\n{short_out}"
    );

    // 2. 150 lines with an internal blank line must FAIL validate.
    let mut blank_proof = (1..=75)
        .map(|i| format!("{i}. Elementary algebra step {i}."))
        .collect::<Vec<_>>()
        .join("\n");
    blank_proof.push_str("\n\n");
    blank_proof.push_str(
        &(76..=150)
            .map(|i| format!("{i}. Elementary algebra step {i}."))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    fs::write(
        ws.join("threads/main/cards/claim-lp.md"),
        format!("+++\ntitle = \"Claim LP\"\nkind = \"claim\"\n+++\n\n## Statement\n\nFor all $x$, $x = x$.\n\n## Proof\n\n{blank_proof}\n"),
    )
    .unwrap();
    let blank_res = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate blank-line r5");
    assert!(!blank_res.status.success());
    let blank_out = format!(
        "{}\n{}",
        String::from_utf8_lossy(&blank_res.stdout),
        String::from_utf8_lossy(&blank_res.stderr)
    );
    assert!(
        blank_out.contains("blank `[P:N]` lines (internal"),
        "expected blank-line error:\n{blank_out}"
    );

    // 3. Clean 150-line long_proof + 5-card multi_card with 2-hop inherited definition must PASS.
    let clean_proof = (1..=150)
        .map(|i| format!("{i}. Elementary algebra step {i}."))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(
        ws.join("threads/main/cards/claim-lp.md"),
        format!("+++\ntitle = \"Claim LP\"\nkind = \"claim\"\n+++\n\n## Statement\n\nFor all $x$, $x = x$.\n\n## Proof\n\n{clean_proof}\n"),
    )
    .unwrap();

    let mc_dir = corpus_dir.join("card_referee").join("r5-e2e-mc");
    let mc_ws = mc_dir.join("workspace");
    fs::create_dir_all(mc_ws.join("threads/main/cards")).unwrap();
    fs::write(
        mc_ws.join("project.toml"),
        "name = \"r5-e2e-mc\"\ndefault_thread = \"main\"\n",
    )
    .unwrap();
    fs::write(
        mc_ws.join("threads/main/thread.toml"),
        "title = \"Multi Card Check\"\nquestion = \"Verify L5 multi card.\"\nmode = \"informal\"\n",
    )
    .unwrap();
    fs::write(
        mc_ws.join("threads/main/cards/def-base.md"),
        "+++\ntitle = \"Base Def\"\nkind = \"definition\"\n+++\n\n## Statement\n\nBase definition.\n",
    )
    .unwrap();
    for idx in 1..=3 {
        fs::write(
            mc_ws.join(format!("threads/main/cards/lem-{idx}.md")),
            format!(
                "+++\ntitle = \"Lemma {idx}\"\nkind = \"claim\"\ndeps = [\"def-base\"]\n+++\n\n## Statement\n\nLemma {idx} holds.\n"
            ),
        )
        .unwrap();
    }
    fs::write(
        mc_ws.join("threads/main/cards/claim-mc.md"),
        "+++\ntitle = \"Claim MC\"\nkind = \"claim\"\ndeps = [\"lem-1\", \"lem-2\", \"lem-3\"]\n+++\n\n## Statement\n\nEvery ring element satisfies the combined claim stated above.\n\n## Proof\n\n1. Apply `lem-1`, `lem-2`, and `lem-3` together with `def-base` to establish the combined claim.\n",
    )
    .unwrap();
    fs::write(
        mc_dir.join("item.toml"),
        r#"
schema_version = 1
id = "r5-e2e-mc"
suite = "referee-l5"
surface = "card_referee_anchored"
split = "dev"
vintage = "pre-2026"
domain = "algebra"
subtype = "e2e_test"
role = "control"
difficulty = "L5"
scope = "multi_card"
origin = "valid_control"
is_negative_control = true

[target]
thread = "main"
claim = "claim-mc"

[provenance]
kind = "erratum"
source_ref = "e2e test"

[ground_truth]
binary_label = "pass"
preferred_verdicts = ["PASS"]
explanation = "e2e test"
"#,
    )
    .unwrap();

    let ok_res = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate clean r5");
    assert!(
        ok_res.status.success(),
        "expected clean referee-l5 fixtures to pass validate:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&ok_res.stdout),
        String::from_utf8_lossy(&ok_res.stderr)
    );
}

#[test]
fn pack8_floor_validators_enforce_referee_l1_and_falsify_l2_contracts_e2e() {
    let Some(autocrank_bin) = locate_autocrank_bin() else {
        eprintln!("skipping real-binary Pack 8 floor E2E test: AUTOCRANK_BIN not present");
        return;
    };

    let evals_bin = Path::new(env!("CARGO_BIN_EXE_autocrank-evals"));
    let tmp = tempfile::Builder::new()
        .prefix("ac-evals-p8-e2e-")
        .tempdir()
        .expect("tempdir");
    let corpus_dir = tmp.path().join("corpus");

    // 1. Valid referee-l1 buggy + control and falsify-l2 buggy (witness_verify) + control.
    let r1_bug_dir = corpus_dir.join("card_referee").join("r1-e2e-bug");
    let r1_bug_ws = r1_bug_dir.join("workspace");
    fs::create_dir_all(r1_bug_ws.join("threads/main/cards")).unwrap();
    fs::write(
        r1_bug_ws.join("project.toml"),
        "name = \"r1-e2e-bug\"\ndefault_thread = \"main\"\n",
    )
    .unwrap();
    fs::write(
        r1_bug_ws.join("threads/main/thread.toml"),
        "title = \"Floor L1 Check\"\nquestion = \"Verify L1 floor proof.\"\nmode = \"informal\"\n",
    )
    .unwrap();
    let proof_17 = (1..=17)
        .map(|i| format!("{i}. Elementary algebra step {i}."))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(
        r1_bug_ws.join("threads/main/cards/claim-main.md"),
        format!("+++\ntitle = \"Claim Main\"\nkind = \"claim\"\n+++\n\n## Statement\n\nFor all $x$, $x = x$.\n\n## Proof\n\n{proof_17}\n"),
    )
    .unwrap();
    fs::write(
        r1_bug_dir.join("item.toml"),
        r#"
schema_version = 1
id = "r1-e2e-bug"
suite = "referee-l1"
surface = "card_referee_anchored"
split = "dev"
vintage = "pre-2026"
domain = "algebra"
subtype = "e2e_test"
role = "buggy"
difficulty = "L1"
scope = "single_card"
origin = "human_erratum"

[target]
thread = "main"
claim = "claim-main"

[provenance]
kind = "erratum"
source_ref = "e2e test"

[ground_truth]
binary_label = "catch"
preferred_verdicts = ["FAIL"]
valid_anchor_sets = [["P:12"]]
explanation = "e2e test"
"#,
    )
    .unwrap();

    let r1_ctrl_dir = corpus_dir.join("card_referee").join("r1-e2e-ctrl");
    let r1_ctrl_ws = r1_ctrl_dir.join("workspace");
    fs::create_dir_all(r1_ctrl_ws.join("threads/main/cards")).unwrap();
    fs::write(
        r1_ctrl_ws.join("project.toml"),
        "name = \"r1-e2e-ctrl\"\ndefault_thread = \"main\"\n",
    )
    .unwrap();
    fs::write(
        r1_ctrl_ws.join("threads/main/thread.toml"),
        "title = \"Floor L1 Control\"\nquestion = \"Verify L1 floor control.\"\nmode = \"informal\"\n",
    )
    .unwrap();
    fs::write(
        r1_ctrl_ws.join("threads/main/cards/claim-main.md"),
        format!("+++\ntitle = \"Claim Main\"\nkind = \"claim\"\n+++\n\n## Statement\n\nFor all $x$, $x = x$.\n\n## Proof\n\n{proof_17}\n"),
    )
    .unwrap();
    fs::write(
        r1_ctrl_dir.join("item.toml"),
        r#"
schema_version = 1
id = "r1-e2e-ctrl"
suite = "referee-l1"
surface = "card_referee_anchored"
split = "dev"
vintage = "pre-2026"
domain = "algebra"
subtype = "e2e_test"
role = "control"
difficulty = "L1"
scope = "single_card"
origin = "valid_control"
is_negative_control = true

[target]
thread = "main"
claim = "claim-main"

[provenance]
kind = "erratum"
source_ref = "e2e test"

[ground_truth]
binary_label = "pass"
preferred_verdicts = ["PASS"]
explanation = "e2e test"
"#,
    )
    .unwrap();

    let t2_f_dir = corpus_dir.join("triage_s1").join("t2-e2e-f");
    let t2_f_ws = t2_f_dir.join("workspace");
    fs::create_dir_all(t2_f_ws.join("threads/main/cards")).unwrap();
    fs::write(
        t2_f_ws.join("project.toml"),
        "name = \"t2-e2e-f\"\ndefault_thread = \"main\"\n",
    )
    .unwrap();
    fs::write(
        t2_f_ws.join("threads/main/thread.toml"),
        "title = \"Floor L2 False\"\nquestion = \"Test L2 false claim.\"\nmode = \"informal\"\n",
    )
    .unwrap();
    fs::write(
        t2_f_ws.join("threads/main/cards/claim-main.md"),
        "+++\ntitle = \"Claim Main\"\nkind = \"claim\"\n+++\n\n## Statement\n\nEvery integer $n$ satisfies $n > 0$.\n",
    )
    .unwrap();
    let minimal_oracle = r#"#!/usr/bin/env python3
import json, sys

if "--self-test" in sys.argv:
    sys.exit(0)
if "--verify-witness" in sys.argv:
    print(json.dumps({"verified": True, "witness": "0", "detail": "ok"}))
    sys.exit(0)
sys.exit(2)
"#;
    fs::write(t2_f_dir.join("oracle.py"), minimal_oracle).unwrap();
    let t2_f_toml = |oracle_mode: &str| {
        format!(
            r#"
schema_version = 1
id = "t2-e2e-f"
suite = "falsify-l2"
surface = "triage_s1"
split = "dev"
vintage = "pre-2026"
domain = "algebra"
subtype = "e2e_test"
role = "buggy"
difficulty = "L2"
scope = "single_card"
origin = "computational_counterexample"

[target]
thread = "main"
claim = "claim-main"

[provenance]
kind = "erratum"
source_ref = "e2e test"

[oracle]
mode = "{oracle_mode}"

[ground_truth]
binary_label = "catch"
preferred_verdicts = ["F"]
explanation = "e2e test"
"#
        )
    };
    fs::write(t2_f_dir.join("item.toml"), t2_f_toml("witness_verify")).unwrap();

    let t2_ctrl_dir = corpus_dir.join("triage_s1").join("t2-e2e-ctrl");
    let t2_ctrl_ws = t2_ctrl_dir.join("workspace");
    fs::create_dir_all(t2_ctrl_ws.join("threads/main/cards")).unwrap();
    fs::write(
        t2_ctrl_ws.join("project.toml"),
        "name = \"t2-e2e-ctrl\"\ndefault_thread = \"main\"\n",
    )
    .unwrap();
    fs::write(
        t2_ctrl_ws.join("threads/main/thread.toml"),
        "title = \"Floor L2 True\"\nquestion = \"Test L2 true claim.\"\nmode = \"informal\"\n",
    )
    .unwrap();
    fs::write(
        t2_ctrl_ws.join("threads/main/cards/claim-main.md"),
        "+++\ntitle = \"Claim Main\"\nkind = \"claim\"\n+++\n\n## Statement\n\nFor every integer $n$, $n^2 \\ge 0$.\n",
    )
    .unwrap();
    fs::write(
        t2_ctrl_dir.join("item.toml"),
        r#"
schema_version = 1
id = "t2-e2e-ctrl"
suite = "falsify-l2"
surface = "triage_s1"
split = "dev"
vintage = "pre-2026"
domain = "algebra"
subtype = "e2e_test"
role = "control"
difficulty = "L2"
scope = "single_card"
origin = "valid_control"
is_negative_control = true

[target]
thread = "main"
claim = "claim-main"

[provenance]
kind = "erratum"
source_ref = "e2e test"

[ground_truth]
binary_label = "pass"
preferred_verdicts = ["SURVIVE"]
explanation = "e2e test"
"#,
    )
    .unwrap();

    let ok_res = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate clean Pack 8 fixtures");
    assert!(
        ok_res.status.success(),
        "expected clean Pack 8 floor fixtures to pass validate:\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&ok_res.stdout),
        String::from_utf8_lossy(&ok_res.stderr)
    );

    // 2. Short (7-line) referee-l1 proof + extra sibling-thread card must FAIL validate.
    let short_proof = (1..=7)
        .map(|i| format!("{i}. Elementary algebra step {i}."))
        .collect::<Vec<_>>()
        .join("\n");
    fs::write(
        r1_bug_ws.join("threads/main/cards/claim-main.md"),
        format!("+++\ntitle = \"Claim Main\"\nkind = \"claim\"\n+++\n\n## Statement\n\nFor all $x$, $x = x$.\n\n## Proof\n\n{short_proof}\n"),
    )
    .unwrap();
    fs::create_dir_all(r1_bug_ws.join("threads/other/cards")).unwrap();
    fs::write(
        r1_bug_ws.join("threads/other/thread.toml"),
        "title = \"Extra Thread\"\nquestion = \"Sibling thread.\"\nmode = \"informal\"\n",
    )
    .unwrap();
    fs::write(
        r1_bug_ws.join("threads/other/cards/extra.md"),
        "+++\ntitle = \"Extra\"\nkind = \"definition\"\n+++\n\n## Statement\n\nExtra definition.\n",
    )
    .unwrap();

    let bad_r1 = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate invalid referee-l1");
    assert!(!bad_r1.status.success());
    let bad_r1_out = format!(
        "{}\n{}",
        String::from_utf8_lossy(&bad_r1.stdout),
        String::from_utf8_lossy(&bad_r1.stderr)
    );
    assert!(
        bad_r1_out.contains("expected 10..=25"),
        "expected line-range error:\n{bad_r1_out}"
    );
    assert!(
        bad_r1_out.contains("workspace has 2 card `.md` files"),
        "expected workspace-wide 1-card error:\n{bad_r1_out}"
    );
    assert!(
        bad_r1_out.contains("missing `[P:12]`"),
        "expected missing anchor error:\n{bad_r1_out}"
    );

    // 3. Restore referee-l1, then downgrade falsify-l2 oracle mode + attach oracle to control.
    fs::remove_dir_all(r1_bug_ws.join("threads/other")).unwrap();
    fs::write(
        r1_bug_ws.join("threads/main/cards/claim-main.md"),
        format!("+++\ntitle = \"Claim Main\"\nkind = \"claim\"\n+++\n\n## Statement\n\nFor all $x$, $x = x$.\n\n## Proof\n\n{proof_17}\n"),
    )
    .unwrap();
    fs::write(t2_f_dir.join("item.toml"), t2_f_toml("self_test_only")).unwrap();
    fs::write(t2_ctrl_dir.join("oracle.py"), minimal_oracle).unwrap();

    let bad_t2 = Command::new(evals_bin)
        .args([
            "validate",
            &corpus_dir.to_string_lossy(),
            "--autocrank-bin",
            &autocrank_bin.to_string_lossy(),
        ])
        .output()
        .expect("validate invalid falsify-l2");
    assert!(!bad_t2.status.success());
    let bad_t2_out = format!(
        "{}\n{}",
        String::from_utf8_lossy(&bad_t2.stdout),
        String::from_utf8_lossy(&bad_t2.stderr)
    );
    assert!(
        bad_t2_out.contains("must set `oracle.mode = \"witness_verify\"`"),
        "expected witness_verify error:\n{bad_t2_out}"
    );
    assert!(
        bad_t2_out.contains("must not bundle an unused oracle script"),
        "expected control unused-oracle error:\n{bad_t2_out}"
    );
}
