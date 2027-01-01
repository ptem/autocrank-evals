//! Sandboxed execution of `oracle.py` witness verifiers and custom external scorers.
//!
//! Runs untrusted Python scripts strictly inside an OS sandbox:
//! - Linux: `bubblewrap` (`--clearenv`, `--die-with-parent`, `--new-session`,
//!   `--unshare-net`, `--cap-drop ALL`, and minimal read-only system binds, never `--ro-bind / /`).
//! - macOS: Seatbelt (`/usr/bin/sandbox-exec`) with `(deny default)`, no network,
//!   read-only system/Python roots and script directory, explicit `$HOME` secret denies,
//!   and read-write scoped strictly to a fresh per-invocation temporary scratch directory.
//!
//! Uses a dedicated stdin writer thread and a hard wall-clock timeout on every invocation.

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

/// Resolve the active `python3` executable and any custom non-system prefix directories
/// (such as a Python virtualenv, Nix profile, or Homebrew/pyenv prefix) that must be
/// mounted/allowed read-only inside the sandbox.
fn resolve_python3_paths() -> (PathBuf, Vec<PathBuf>) {
    let mut exec_path = PathBuf::from("/usr/bin/python3");
    if let Ok(path_var) = env::var("PATH") {
        for dir in env::split_paths(&path_var) {
            let candidate = dir.join("python3");
            if candidate.is_file() {
                exec_path = if candidate.is_absolute() {
                    candidate
                } else {
                    env::current_dir()
                        .map(|cwd| cwd.join(&candidate))
                        .unwrap_or(candidate)
                };
                break;
            }
        }
    }

    let home_dir = env::var_os("HOME").map(PathBuf::from);
    let home_canon = home_dir.as_deref().and_then(|h| fs::canonicalize(h).ok());

    let mut prefixes = BTreeSet::new();
    let mut candidates = vec![exec_path.clone()];
    if let Ok(canon) = fs::canonicalize(&exec_path)
        && canon != exec_path
    {
        candidates.push(canon);
    }
    for bin in candidates {
        if let Some(bin_dir) = bin.parent() {
            let prefix = bin_dir.parent().unwrap_or(bin_dir);
            let is_home =
                home_dir.as_deref() == Some(prefix) || home_canon.as_deref() == Some(prefix);
            if prefix != Path::new("/") && !is_home && prefix.exists() {
                prefixes.insert(prefix.to_path_buf());
                if let Ok(canon_prefix) = fs::canonicalize(prefix)
                    && canon_prefix != Path::new("/")
                    && home_canon.as_deref() != Some(canon_prefix.as_path())
                {
                    prefixes.insert(canon_prefix);
                }
            }
        }
    }
    (exec_path, prefixes.into_iter().collect())
}

/// Collect minimal read-only system binds required to execute `python3` cleanly on
/// both NixOS and standard FHS Linux without ever binding host `/` or `$HOME`.
#[cfg(any(target_os = "linux", test))]
fn collect_minimal_ro_binds(extra_prefixes: &[PathBuf]) -> Vec<PathBuf> {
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
    for prefix in extra_prefixes {
        if prefix != Path::new("/")
            && !binds.iter().any(|existing| prefix.starts_with(existing))
            && prefix.exists()
        {
            binds.insert(prefix.clone());
        }
    }
    binds.into_iter().collect()
}

#[cfg(any(target_os = "macos", test))]
const SEATBELT_SYSTEM_RO_ROOTS: &[&str] = &[
    "/System",
    "/usr",
    "/bin",
    "/sbin",
    "/Library",
    "/Applications",
    "/opt/homebrew",
    "/opt/local",
    "/nix/store",
    "/etc",
    "/private/etc",
    "/var/db",
    "/private/var/db",
    "/private/var/select",
    "/dev",
];

#[cfg(any(target_os = "macos", test))]
const SEATBELT_HOME_SECRET_SUBPATHS: &[&str] = &[
    ".ssh",
    ".aws",
    ".gnupg",
    ".config",
    ".kube",
    ".docker",
    ".netrc",
    ".git-credentials",
    ".npmrc",
    ".pypirc",
    "Library/Keychains",
];

/// Escape a path for a macOS Seatbelt (SBPL) string literal, rejecting NUL or ASCII control bytes.
#[cfg(any(target_os = "macos", test))]
fn escape_sbpl_path(path: &Path) -> Result<String> {
    let raw = path
        .to_str()
        .ok_or_else(|| anyhow!("sandbox path is not valid UTF-8: {}", path.display()))?;
    let trimmed = if raw.len() > 1 {
        raw.trim_end_matches('/')
    } else {
        raw
    };
    let mut out = String::with_capacity(trimmed.len());
    for ch in trimmed.chars() {
        if (ch as u32) < 0x20 || ch as u32 == 0x7f {
            bail!(
                "sandbox path contains disallowed control character: {}",
                path.display()
            );
        }
        if ch == '\\' || ch == '"' {
            out.push('\\');
        }
        out.push(ch);
    }
    Ok(out)
}

/// Render a strict no-network macOS Seatbelt (SBPL) profile for running `oracle.py` or an
/// external scorer script. Mirrors `autocrank`'s macOS 15 SBPL baseline while scoping read-only
/// access strictly to system/Python roots and `script_dir`, and read-write strictly to `scratch_dir`.
#[cfg(any(target_os = "macos", test))]
fn build_seatbelt_oracle_profile(
    script_dir: &Path,
    scratch_dir: &Path,
    python_prefixes: &[PathBuf],
    home_dir: Option<&Path>,
) -> Result<String> {
    let mut out = String::new();
    out.push_str("(version 1)\n");
    out.push_str("(deny default)\n");
    out.push_str("(allow process-exec)\n");
    out.push_str("(allow process-fork)\n");
    out.push_str("(allow process-info* (target same-sandbox))\n");
    out.push_str("(allow signal (target same-sandbox))\n");
    out.push_str("(allow mach-priv-task-port (target same-sandbox))\n");
    out.push_str("(allow sysctl-read)\n");
    out.push_str(
        "(allow sysctl-write (sysctl-name \"kern.grade_cputype\") (sysctl-name \"kern.tcsm_enable\"))\n",
    );
    out.push_str(
        "(allow mach-lookup\n\
         \x20 (global-name \"com.apple.system.logger\")\n\
         \x20 (global-name \"com.apple.system.notification_center\")\n\
         \x20 (global-name \"com.apple.system.opendirectoryd.libinfo\")\n\
         \x20 (global-name \"com.apple.CoreServices.coreservicesd\")\n\
         \x20 (global-name \"com.apple.bsd.dirhelper\")\n\
         \x20 (global-name \"com.apple.cfprefsd.daemon\")\n\
         \x20 (global-name \"com.apple.cfprefsd.agent\"))\n",
    );
    out.push_str(
        "(allow user-preference-read\n\
         \x20 (preference-domain \"kCFPreferencesAnyApplication\")\n\
         \x20 (preference-domain \"com.apple.CoreFoundation\")\n\
         \x20 (preference-domain \".GlobalPreferences\"))\n",
    );
    out.push_str("(allow ipc-posix-sem)\n");
    out.push_str("(allow ipc-posix-shm)\n");
    out.push_str("(allow iokit-open (iokit-registry-entry-class \"RootDomainUserClient\"))\n");
    out.push_str("(allow iokit-get-properties)\n");
    out.push_str("(allow system-mac-syscall (mac-policy-name \"vnguard\"))\n");
    out.push_str("(allow system-mac-syscall (require-all (mac-policy-name \"Sandbox\") (mac-syscall-number 67)))\n");
    out.push_str("(allow system-fsctl (fsctl-command FSIOC_CAS_BSDFLAGS))\n");
    out.push_str("(allow file-read-metadata)\n");
    out.push_str("(allow file-test-existence)\n");
    out.push_str("(allow file-map-executable)\n");
    out.push_str("(allow file-read* (literal \"/\"))\n");
    out.push_str("(allow file-ioctl (literal \"/dev/null\") (literal \"/dev/zero\") (literal \"/dev/random\") (literal \"/dev/urandom\") (literal \"/dev/dtracehelper\") (literal \"/dev/tty\"))\n");

    for root in SEATBELT_SYSTEM_RO_ROOTS {
        let esc = escape_sbpl_path(Path::new(root))?;
        out.push_str(&format!("(allow file-read* (subpath \"{esc}\"))\n"));
    }

    let home_canon = home_dir.map(|h| fs::canonicalize(h).unwrap_or_else(|_| h.to_path_buf()));
    let mut allowed_ro = BTreeSet::new();
    for prefix in python_prefixes {
        let canon = fs::canonicalize(prefix).unwrap_or_else(|_| prefix.clone());
        let covered = SEATBELT_SYSTEM_RO_ROOTS
            .iter()
            .any(|r| canon.starts_with(r));
        let is_home =
            home_dir == Some(prefix.as_path()) || home_canon.as_deref() == Some(canon.as_path());
        if !covered && !is_home && canon != Path::new("/") && allowed_ro.insert(canon.clone()) {
            let esc = escape_sbpl_path(&canon)?;
            out.push_str(&format!("(allow file-read* (subpath \"{esc}\"))\n"));
        }
    }

    let script_canon = fs::canonicalize(script_dir).unwrap_or_else(|_| script_dir.to_path_buf());
    if script_canon == Path::new("/") || home_canon.as_deref() == Some(script_canon.as_path()) {
        bail!(
            "refusing to expose {} as oracle script_dir under macOS Seatbelt",
            script_canon.display()
        );
    }
    let script_esc = escape_sbpl_path(&script_canon)?;
    out.push_str(&format!("(allow file-read* (subpath \"{script_esc}\"))\n"));

    // Explicit secret-subtree denies after RO allows (SBPL last-match-wins) as defense-in-depth.
    if let Some(home) = home_dir {
        let mut denied = BTreeSet::new();
        for rel in SEATBELT_HOME_SECRET_SUBPATHS {
            let p = home.join(rel);
            let pc = fs::canonicalize(&p).unwrap_or_else(|_| p.clone());
            for cand in [p, pc] {
                if denied.insert(cand.clone()) {
                    let esc = escape_sbpl_path(&cand)?;
                    out.push_str(&format!(
                        "(deny file-read* file-read-data file-read-metadata file-test-existence file-write* (subpath \"{esc}\"))\n"
                    ));
                }
            }
        }
    }

    let scratch_canon = fs::canonicalize(scratch_dir).unwrap_or_else(|_| scratch_dir.to_path_buf());
    let scratch_esc = escape_sbpl_path(&scratch_canon)?;
    out.push_str(&format!(
        "(allow file-read* file-write* (subpath \"{scratch_esc}\"))\n"
    ));

    out.push_str("(allow file-read* file-write* (literal \"/dev/null\"))\n");
    out.push_str("(allow file-read* file-write* (literal \"/dev/zero\"))\n");
    out.push_str("(allow file-read* file-write* (literal \"/dev/tty\"))\n");
    out.push_str("(allow file-read-data file-write-data (subpath \"/dev/fd\"))\n");
    Ok(out)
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
    let (python_bin, python_prefixes) = resolve_python3_paths();

    let (mut cmd, _scratch_guard): (Command, Option<tempfile::TempDir>) = if allow_no_sandbox {
        let mut c = Command::new(&python_bin);
        c.arg(&abs_script).args(extra_args);
        c.env_clear();
        if let Ok(path_val) = env::var("PATH") {
            c.env("PATH", path_val);
        }
        c.env("PYTHONDONTWRITEBYTECODE", "1");
        (c, None)
    } else {
        #[cfg(target_os = "linux")]
        {
            let script_name = abs_script
                .file_name()
                .and_then(|s| s.to_str())
                .ok_or_else(|| anyhow!("invalid script filename: {}", abs_script.display()))?;
            let python_str = python_bin.to_string_lossy().into_owned();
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
            for bind in collect_minimal_ro_binds(&python_prefixes) {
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
            (c, None)
        }
        #[cfg(target_os = "macos")]
        {
            let scratch = tempfile::Builder::new()
                .prefix("ac-eval-oracle-")
                .tempdir()
                .context("create macOS oracle scratch dir")?;
            let scratch_canon =
                fs::canonicalize(scratch.path()).unwrap_or_else(|_| scratch.path().to_path_buf());
            let home_dir = env::var_os("HOME").map(PathBuf::from);
            let profile = build_seatbelt_oracle_profile(
                script_dir,
                &scratch_canon,
                &python_prefixes,
                home_dir.as_deref(),
            )?;
            let mut c = Command::new("/usr/bin/sandbox-exec");
            c.args(["-p", &profile, "--"]);
            c.arg(&python_bin);
            c.arg(&abs_script);
            c.args(extra_args);
            c.env_clear();
            c.env("HOME", &scratch_canon);
            c.env("TMPDIR", &scratch_canon);
            c.env("PYTHONDONTWRITEBYTECODE", "1");
            c.env("PATH", "/usr/bin:/bin");
            c.current_dir(&scratch_canon);
            (c, Some(scratch))
        }
        #[cfg(not(any(target_os = "linux", target_os = "macos")))]
        {
            let _ = (script_dir, python_prefixes);
            bail!(
                "no supported OS sandbox backend on {}; pass --allow-no-sandbox to run unsandboxed",
                std::env::consts::OS
            );
        }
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

/// Known math Python libraries checked upfront before running `oracle.py` or `autocrank-eval`.
pub const MATH_PYTHON_MODULES: &[&str] = &["sympy", "numpy", "scipy", "mpmath"];

/// Scan Python source text for imports of known math packages so `run` can fail loud before
/// Trial 1 if an active `oracle.py` or `run_checks` script would fail with `ModuleNotFoundError`.
#[must_use]
pub fn required_math_modules_in_str(raw: &str) -> BTreeSet<&'static str> {
    let mut needed = BTreeSet::new();
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let code = trimmed.split('#').next().unwrap_or(trimmed);
        for &pkg in MATH_PYTHON_MODULES {
            let matches_import = code.strip_prefix("import ").is_some_and(|rest| {
                rest.split(',').any(|clause| {
                    let name = clause.split_whitespace().next().unwrap_or("");
                    name == pkg || name.starts_with(&format!("{pkg}."))
                })
            });
            let matches_from = code.strip_prefix("from ").is_some_and(|rest| {
                let name = rest.split_whitespace().next().unwrap_or("");
                name == pkg || name.starts_with(&format!("{pkg}."))
            });
            if matches_import || matches_from {
                needed.insert(pkg);
            }
        }
    }
    needed
}

/// Scan a Python script file for imports of known math packages.
#[must_use]
pub fn required_math_modules_for_script(script_path: &Path) -> BTreeSet<&'static str> {
    let Ok(raw) = fs::read_to_string(script_path) else {
        return BTreeSet::new();
    };
    required_math_modules_in_str(&raw)
}

/// Probe which requested Python modules are missing inside the active sandboxed `python3`
/// environment (`bwrap` on Linux, Seatbelt on macOS, or unsandboxed when `allow_no_sandbox`).
pub fn check_python_modules_available(
    modules: &[&str],
    allow_no_sandbox: bool,
) -> Result<Vec<String>> {
    if modules.is_empty() {
        return Ok(Vec::new());
    }
    let tmp = tempfile::Builder::new()
        .prefix("ac-eval-pyprobe-")
        .tempdir()
        .context("create python module probe tempdir")?;
    let probe = tmp.path().join("probe_modules.py");
    fs::write(
        &probe,
        r#"import importlib.util, json, sys
missing = [m for m in sys.argv[1:] if importlib.util.find_spec(m) is None]
print(json.dumps(missing))
"#,
    )?;
    let args: Vec<String> = modules.iter().map(|m| (*m).to_owned()).collect();
    let out = run_script_sandboxed(
        &probe,
        &args,
        None,
        Duration::from_secs(10),
        allow_no_sandbox,
    )?;
    if out.timed_out {
        bail!("python3 module preflight probe timed out (>10s)");
    }
    if out.exit_code != Some(0) {
        bail!(
            "python3 module preflight probe failed (exit {:?}): {}",
            out.exit_code,
            out.stderr.trim()
        );
    }
    let missing: Vec<String> = serde_json::from_str(out.stdout.trim()).with_context(|| {
        format!(
            "parse python3 module preflight output: {}",
            out.stdout.trim()
        )
    })?;
    Ok(missing)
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

        // Always exercise the unsandboxed roundtrip; live OS sandbox execution is also verified below when available.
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

        // When the native OS sandbox (`bwrap` on Linux, Seatbelt on macOS) is available,
        // verify sandboxed execution succeeds, can write to TMPDIR, and blocks writes to script_dir.
        if crate::runner::check_sandbox_preflight().0 {
            run_oracle_self_test(&oracle, 10, false).unwrap();
            let sb_good = run_oracle_witness_verify(
                &oracle,
                &serde_json::json!({"witness": "n = 40"}),
                10,
                false,
            );
            assert_eq!(sb_good.status, WitnessStatus::Verified);

            let ro_probe = tmp.path().join("probe_ro.py");
            fs::write(
                &ro_probe,
                r#"import os, pathlib, sys
tmp_file = pathlib.Path(os.environ["TMPDIR"]) / "ok.txt"
tmp_file.write_text("ok")
p = pathlib.Path(__file__).with_name("must_not_write.txt")
try:
    p.write_text("escaped")
    sys.exit(2)
except OSError:
    sys.exit(0)
"#,
            )
            .unwrap();
            run_oracle_self_test(&ro_probe, 10, false).unwrap();
        }
    }

    #[test]
    fn seatbelt_oracle_profile_denies_network_escapes_paths_and_scopes_access() {
        let tmp = tempfile::tempdir().unwrap();
        let home = tmp.path().join("home");
        let script_dir = tmp.path().join("item");
        let scratch_dir = tmp.path().join("scratch");
        let venv_dir = home.join("my-venv");
        fs::create_dir_all(&home).unwrap();
        fs::create_dir_all(&script_dir).unwrap();
        fs::create_dir_all(&scratch_dir).unwrap();
        fs::create_dir_all(&venv_dir).unwrap();

        let profile = build_seatbelt_oracle_profile(
            &script_dir,
            &scratch_dir,
            &[venv_dir.clone(), home.clone(), PathBuf::from("/")],
            Some(&home),
        )
        .unwrap();

        assert!(profile.contains("(deny default)"));
        assert!(!profile.contains("(allow network"));
        let script_canon = fs::canonicalize(&script_dir).unwrap();
        let scratch_canon = fs::canonicalize(&scratch_dir).unwrap();
        let venv_canon = fs::canonicalize(&venv_dir).unwrap();
        let home_canon = fs::canonicalize(&home).unwrap();
        assert!(profile.contains(&format!(
            "(allow file-read* (subpath \"{}\"))",
            script_canon.display()
        )));
        assert!(!profile.contains(&format!(
            "(allow file-read* file-write* (subpath \"{}\"))",
            script_canon.display()
        )));
        assert!(profile.contains(&format!(
            "(allow file-read* file-write* (subpath \"{}\"))",
            scratch_canon.display()
        )));
        assert!(profile.contains(&format!(
            "(allow file-read* (subpath \"{}\"))",
            venv_canon.display()
        )));
        assert!(!profile.contains(&format!(
            "(allow file-read* (subpath \"{}\"))",
            home_canon.display()
        )));
        assert!(profile.contains(".ssh"));

        // Reject exposing `$HOME` or `/` directly as script_dir.
        assert!(build_seatbelt_oracle_profile(&home, &scratch_dir, &[], Some(&home)).is_err());
        assert!(build_seatbelt_oracle_profile(Path::new("/"), &scratch_dir, &[], None).is_err());

        // Escape quotes/backslashes and reject control characters.
        assert_eq!(
            escape_sbpl_path(Path::new(r#"/tmp/a"b\c/"#)).unwrap(),
            r#"/tmp/a\"b\\c"#
        );
        assert!(escape_sbpl_path(Path::new("/tmp/bad\npath")).is_err());
    }

    #[test]
    fn python_module_scanner_and_preflight_probe_work() {
        let tmp = tempfile::tempdir().unwrap();
        let script = tmp.path().join("oracle.py");
        fs::write(
            &script,
            "# import scipy\nimport json, sympy as sp\nfrom mpmath import mp\nfrom numpy.linalg import eigvalsh\n",
        )
        .unwrap();
        let mods = required_math_modules_for_script(&script);
        assert_eq!(mods, BTreeSet::from(["mpmath", "numpy", "sympy"]));

        let stdlib_only = tmp.path().join("stdlib.py");
        fs::write(&stdlib_only, "import json, math, sys\n").unwrap();
        assert!(required_math_modules_for_script(&stdlib_only).is_empty());

        let missing =
            check_python_modules_available(&["json", "nonexistent_ac_eval_mod_xyz"], true).unwrap();
        assert_eq!(missing, vec!["nonexistent_ac_eval_mod_xyz".to_owned()]);
    }
}
