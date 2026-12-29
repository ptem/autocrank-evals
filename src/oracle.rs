//! Sandboxed execution of `oracle.py` witness verifiers and custom external scorers.
//!
//! Runs untrusted Python scripts strictly inside `bubblewrap` (`--clearenv`,
//! `--die-with-parent`, `--new-session`, `--unshare-net`, `--cap-drop ALL`, and
//! minimal read-only system binds, never `--ro-bind / /`) with a dedicated stdin
//! writer thread and a hard timeout.

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

pub const DEFAULT_ORACLE_TIMEOUT_SECS: u64 = 15;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WitnessStatus {
    Verified,
    Rejected,
    Error,
    #[default]
    Unchecked,
    NotApplicable,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct WitnessVerification {
    pub status: WitnessStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExternalScorerResult {
    pub primary_correct: bool,
    #[serde(default)]
    pub false_positive: bool,
    #[serde(default)]
    pub false_negative: bool,
    #[serde(default)]
    pub abstained: bool,
    #[serde(default)]
    pub diagnostics: BTreeMap<String, Value>,
}

struct SandboxedOutput {
    exit_code: Option<i32>,
    stdout: String,
    stderr: String,
    timed_out: bool,
}

fn resolve_python3_binary() -> PathBuf {
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join("python3");
            if candidate.is_file() {
                return fs::canonicalize(&candidate).unwrap_or(candidate);
            }
        }
    }
    PathBuf::from("/usr/bin/python3")
}

/// Collect minimal read-only system binds required to execute `python3` cleanly on
/// both NixOS and standard FHS Linux without ever binding host `/` or `$HOME`.
fn collect_minimal_ro_binds(python_bin: &Path) -> Vec<PathBuf> {
    let mut binds: BTreeSet<PathBuf> = BTreeSet::new();
    for sys_path in [
        "/usr",
        "/lib",
        "/lib64",
        "/bin",
        "/sbin",
        "/nix",
        "/etc/alternatives",
        "/etc/ld.so.cache",
        "/etc/ld.so.conf",
        "/etc/ld.so.conf.d",
    ] {
        let p = Path::new(sys_path);
        if p.exists() {
            binds.insert(p.to_path_buf());
        }
    }
    // If python3 lives inside a custom venv or prefix outside standard system dirs,
    // bind its parent prefix read-only (never binding `/`).
    if let Some(bin_dir) = python_bin.parent() {
        let prefix = bin_dir.parent().unwrap_or(bin_dir);
        if prefix != Path::new("/")
            && !binds.iter().any(|existing| prefix.starts_with(existing))
            && prefix.exists()
        {
            binds.insert(prefix.to_path_buf());
        }
    }
    binds.into_iter().collect()
}

fn run_script_sandboxed(
    script_path: &Path,
    extra_args: &[String],
    stdin_payload: Option<&[u8]>,
    timeout: Duration,
    allow_no_sandbox: bool,
) -> Result<SandboxedOutput> {
    let abs_script = fs::canonicalize(script_path)
        .with_context(|| format!("canonicalize script {}", script_path.display()))?;
    if !abs_script.is_file() {
        bail!("script is not a regular file: {}", abs_script.display());
    }
    let script_dir = abs_script
        .parent()
        .ok_or_else(|| anyhow!("script {} has no parent dir", abs_script.display()))?;
    let script_name = abs_script
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("invalid script filename: {}", abs_script.display()))?;
    let python_bin = resolve_python3_binary();
    let python_str = python_bin.to_string_lossy().into_owned();

    let mut cmd = if allow_no_sandbox {
        let mut c = Command::new(&python_bin);
        c.arg(&abs_script).args(extra_args);
        c.env_clear();
        if let Ok(path_val) = env::var("PATH") {
            c.env("PATH", path_val);
        }
        c.env("PYTHONDONTWRITEBYTECODE", "1");
        c
    } else {
        let mut c = Command::new("bwrap");
        c.args([
            "--unshare-net",
            "--unshare-pid",
            "--unshare-ipc",
            "--unshare-uts",
            "--unshare-cgroup-try",
            "--cap-drop",
            "ALL",
            "--die-with-parent",
            "--new-session",
            "--clearenv",
            "--proc",
            "/proc",
            "--dev",
            "/dev",
            "--size",
            "67108864",
            "--tmpfs",
            "/tmp",
            "--setenv",
            "HOME",
            "/tmp",
            "--setenv",
            "TMPDIR",
            "/tmp",
            "--setenv",
            "PYTHONDONTWRITEBYTECODE",
            "1",
            "--setenv",
            "PATH",
            "/usr/bin:/bin",
        ]);
        for bind in collect_minimal_ro_binds(&python_bin) {
            let s = bind.to_string_lossy().into_owned();
            c.args(["--ro-bind", &s, &s]);
        }
        let dir_str = script_dir.to_string_lossy().into_owned();
        c.args(["--ro-bind", &dir_str, "/oracle"]);
        c.args(["--chdir", "/tmp"]);
        c.arg("--");
        c.arg(&python_str);
        c.arg(format!("/oracle/{script_name}"));
        c.args(extra_args);
        c
    };

    cmd.stdin(if stdin_payload.is_some() {
        Stdio::piped()
    } else {
        Stdio::null()
    })
    .stdout(Stdio::piped())
    .stderr(Stdio::piped());

    let mut child = cmd
        .spawn()
        .with_context(|| format!("failed spawning sandboxed script {}", abs_script.display()))?;

    let stdin_handle = if let Some(payload) = stdin_payload {
        let bytes = payload.to_vec();
        let mut stdin_pipe = child
            .stdin
            .take()
            .ok_or_else(|| anyhow!("missing piped stdin for {}", abs_script.display()))?;
        Some(thread::spawn(move || {
            let _ = stdin_pipe.write_all(&bytes);
            let _ = stdin_pipe.flush();
        }))
    } else {
        None
    };

    let mut stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| anyhow!("missing piped stdout for {}", abs_script.display()))?;
    let mut stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| anyhow!("missing piped stderr for {}", abs_script.display()))?;

    let stdout_handle = thread::spawn(move || -> String {
        let mut buf = Vec::new();
        let _ = stdout_pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });
    let stderr_handle = thread::spawn(move || -> String {
        let mut buf = Vec::new();
        let _ = stderr_pipe.read_to_end(&mut buf);
        String::from_utf8_lossy(&buf).into_owned()
    });

    let start = Instant::now();
    let mut timed_out = false;
    let status = loop {
        if let Some(st) = child.try_wait()? {
            break st;
        }
        if start.elapsed() >= timeout {
            timed_out = true;
            let _ = child.kill();
            break child.wait()?;
        }
        thread::sleep(Duration::from_millis(20));
    };

    if let Some(h) = stdin_handle {
        let _ = h.join();
    }
    let stdout = stdout_handle.join().unwrap_or_default();
    let stderr = stderr_handle.join().unwrap_or_default();

    Ok(SandboxedOutput {
        exit_code: if timed_out { None } else { status.code() },
        stdout,
        stderr,
        timed_out,
    })
}

/// Verify an item's `oracle.py --self-test` cleanly inside the sandbox.
pub fn run_oracle_self_test(
    script_path: &Path,
    timeout_secs: u64,
    allow_no_sandbox: bool,
) -> Result<()> {
    let out = run_script_sandboxed(
        script_path,
        &["--self-test".to_owned()],
        None,
        Duration::from_secs(timeout_secs.max(1)),
        allow_no_sandbox,
    )?;
    if out.timed_out {
        bail!("oracle.py --self-test timed out (>{timeout_secs}s)");
    }
    if out.exit_code != Some(0) {
        bail!(
            "oracle.py --self-test failed (exit {:?}):\n{}\n{}",
            out.exit_code,
            out.stdout.trim(),
            out.stderr.trim()
        );
    }
    Ok(())
}

/// Run an opt-in `oracle.py --verify-witness` check against a trial's extracted witness payload.
///
/// Protocol:
/// - Receives JSON on stdin: `{"item_id": ..., "verdict": ..., "witness": ..., "notes": ...}`
/// - Exits `0` (or emits `{"verified": true}` JSON) for Verified.
/// - Exits non-zero with `{"verified": false, "detail": "..."}` (or exit code `1`) for Rejected.
/// - Timeout / spawn failure / malformed error -> `WitnessStatus::Error`.
pub fn run_oracle_witness_verify(
    script_path: &Path,
    payload: &Value,
    timeout_secs: u64,
    allow_no_sandbox: bool,
) -> WitnessVerification {
    let bytes = match serde_json::to_vec(payload) {
        Ok(b) => b,
        Err(e) => {
            return WitnessVerification {
                status: WitnessStatus::Error,
                detail: Some(format!("serialize witness payload: {e}")),
            };
        }
    };
    let out = match run_script_sandboxed(
        script_path,
        &["--verify-witness".to_owned()],
        Some(&bytes),
        Duration::from_secs(timeout_secs.max(1)),
        allow_no_sandbox,
    ) {
        Ok(o) => o,
        Err(e) => {
            return WitnessVerification {
                status: WitnessStatus::Error,
                detail: Some(format!("oracle spawn failed: {e}")),
            };
        }
    };
    if out.timed_out {
        return WitnessVerification {
            status: WitnessStatus::Error,
            detail: Some(format!(
                "oracle --verify-witness timed out (>{timeout_secs}s)"
            )),
        };
    }

    let trimmed = out.stdout.trim();
    if let Ok(val) = serde_json::from_str::<Value>(trimmed)
        && let Some(verified) = val.get("verified").and_then(Value::as_bool)
    {
        let detail = val
            .get("detail")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .filter(|s| !s.is_empty());
        return WitnessVerification {
            status: if verified {
                WitnessStatus::Verified
            } else {
                WitnessStatus::Rejected
            },
            detail,
        };
    }

    match out.exit_code {
        Some(0) => WitnessVerification {
            status: WitnessStatus::Verified,
            detail: (!trimmed.is_empty()).then(|| trimmed.chars().take(400).collect()),
        },
        Some(1) => {
            let msg = if !trimmed.is_empty() {
                trimmed
            } else {
                out.stderr.trim()
            };
            WitnessVerification {
                status: WitnessStatus::Rejected,
                detail: (!msg.is_empty()).then(|| msg.chars().take(400).collect()),
            }
        }
        code => WitnessVerification {
            status: WitnessStatus::Error,
            detail: Some(format!(
                "oracle exited {:?}: {}",
                code,
                out.stderr.trim().chars().take(400).collect::<String>()
            )),
        },
    }
}

/// Run a custom sandboxed external scorer script (`scoring.primary = "external_scorer"` or diagnostic).
pub fn run_external_scorer(
    script_path: &Path,
    payload: &Value,
    timeout_secs: u64,
    allow_no_sandbox: bool,
) -> Result<ExternalScorerResult> {
    let bytes = serde_json::to_vec(payload)?;
    let out = run_script_sandboxed(
        script_path,
        &[],
        Some(&bytes),
        Duration::from_secs(timeout_secs.max(1)),
        allow_no_sandbox,
    )?;
    if out.timed_out {
        bail!(
            "external scorer {} timed out (>{timeout_secs}s)",
            script_path.display()
        );
    }
    if out.exit_code != Some(0) {
        bail!(
            "external scorer {} failed (exit {:?}):\nstdout:\n{}\nstderr:\n{}",
            script_path.display(),
            out.exit_code,
            out.stdout.trim(),
            out.stderr.trim()
        );
    }
    let parsed: ExternalScorerResult =
        serde_json::from_str(out.stdout.trim()).with_context(|| {
            format!(
                "external scorer {} returned invalid JSON: {}",
                script_path.display(),
                out.stdout.trim()
            )
        })?;
    Ok(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn witness_verify_and_external_scorer_roundtrip() {
        let tmp = tempfile::tempdir().unwrap();
        let oracle = tmp.path().join("oracle.py");
        fs::write(
            &oracle,
            r#"import json, sys
if "--self-test" in sys.argv:
    sys.exit(0)
if "--verify-witness" in sys.argv:
    data = json.load(sys.stdin)
    ok = "40" in (data.get("witness") or "")
    print(json.dumps({"verified": ok, "detail": "checked n=40"}))
    sys.exit(0 if ok else 1)
"#,
        )
        .unwrap();

        // Use allow_no_sandbox=true in unit tests (sandboxed bwrap is tested when available).
        run_oracle_self_test(&oracle, 10, true).unwrap();
        let good =
            run_oracle_witness_verify(&oracle, &serde_json::json!({"witness": "n = 40"}), 10, true);
        assert_eq!(good.status, WitnessStatus::Verified);

        let bad =
            run_oracle_witness_verify(&oracle, &serde_json::json!({"witness": "n = 7"}), 10, true);
        assert_eq!(bad.status, WitnessStatus::Rejected);

        let scorer = tmp.path().join("scorer.py");
        fs::write(
            &scorer,
            r#"import json, sys
data = json.load(sys.stdin)
ok = data.get("verdict") == "PASS"
print(json.dumps({"primary_correct": ok, "diagnostics": {"len": len(data.get("notes", ""))}}))
"#,
        )
        .unwrap();
        let scored = run_external_scorer(
            &scorer,
            &serde_json::json!({"verdict": "PASS", "notes": "clean"}),
            10,
            true,
        )
        .unwrap();
        assert!(scored.primary_correct);
        assert_eq!(scored.diagnostics["len"], 5);
    }
}
