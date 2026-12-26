//! Trial execution, JSON/ledger ingestion, and suite summary aggregation.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, anyhow, bail};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::materialize::{
    MaterializeOptions, build_isolated_env, materialize_item, run_command_capture,
};
use crate::schema::{
    BenchmarkItem, DiscoveryFilter, Split, Surface, Variant, discover_items, walk_files_sorted,
};
use crate::score::{ScoreInput, TrialScore, score_trial};
use crate::stats::{
    DEFAULT_Z_95, ItemTrialSummary, ProportionCi, summarize_item_trials, wilson_ci,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvalMode {
    Auto,
    Off,
}

impl EvalMode {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Off => "off",
        }
    }
}

#[derive(Debug, Clone)]
pub struct RunOptions {
    pub corpus: PathBuf,
    pub autocrank_bin: PathBuf,
    pub out_dir: PathBuf,
    pub suites: Option<BTreeSet<String>>,
    pub splits: Option<BTreeSet<Split>>,
    pub surfaces: Option<BTreeSet<Surface>>,
    pub ids: Option<BTreeSet<String>>,
    pub include_smoke: bool,
    pub variant: Variant,
    pub k: usize,
    pub driver: String,
    pub model: Option<String>,
    pub effort: String,
    pub eval_mode: EvalMode,
    pub max_eval_rounds: u32,
    pub drivers_toml: Option<PathBuf>,
    pub skip_prechecks: bool,
    pub allow_api_billing: bool,
    pub allow_no_sandbox: bool,
    pub timeout_secs: u64,
    pub jobs: usize,
    pub resume: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub output: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrialRecord {
    pub item_id: String,
    pub surface: Surface,
    pub split: Split,
    pub subtype: String,
    pub is_negative_control: bool,
    pub variant: Variant,
    pub trial: usize,
    pub status: String,
    pub exit_code: Option<i32>,
    pub wall_ms: u64,
    pub verdict: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reviewer: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub driver: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness: Option<String>,
    #[serde(default)]
    pub unanchored_quote: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub proof_audit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub check_audit: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub excerpt_coverage: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub eval_runtime_backend: Option<String>,
    #[serde(default)]
    pub eval_runs_count: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eval_runs: Vec<Value>,
    #[serde(default)]
    pub truncated_items_count: usize,
    #[serde(default)]
    pub policy_flags: Vec<String>,
    #[serde(default)]
    pub warnings: Vec<String>,
    #[serde(default)]
    pub tokens: TokenUsage,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stdout_tail: Option<String>,
    #[serde(default)]
    pub stderr_tail: String,
    pub score: TrialScore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunMeta {
    pub started_at: String,
    pub autocrank_bin: String,
    pub autocrank_git_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autocrank_bin_sha256: Option<String>,
    pub driver: String,
    pub model: Option<String>,
    pub effort: String,
    pub eval_mode: EvalMode,
    pub max_eval_rounds: u32,
    pub variant: Variant,
    pub k: usize,
    pub item_ids: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerItemSummary {
    pub surface: Surface,
    pub split: Split,
    pub subtype: String,
    pub is_negative_control: bool,
    #[serde(flatten)]
    pub agg: ItemTrialSummary,
    #[serde(default)]
    pub fp_mean: f64,
    #[serde(default)]
    pub fp_majority: bool,
    #[serde(default)]
    pub abstain_majority: bool,
    pub verdicts: Vec<Option<String>>,
    pub statuses: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunSummary {
    pub items: usize,
    pub trials: usize,
    pub overall_majority: ProportionCi,
    pub buggy_catch_majority: ProportionCi,
    pub control_fpr_majority: ProportionCi,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buggy_abstain_majority: Option<ProportionCi>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control_abstain_majority: Option<ProportionCi>,
    pub status_counts: BTreeMap<String, usize>,
    pub policy_flag_counts: BTreeMap<String, usize>,
    pub total_tokens: TokenUsage,
    pub total_wall_ms: u64,
    pub per_item: BTreeMap<String, PerItemSummary>,
}

/// Check `agy` settings JSON for BYOK API-key `modelProvider` overrides (e.g. `"gemini"`).
pub fn check_agy_settings_json(raw: &str, path_label: &str) -> Result<()> {
    let val: Value = serde_json::from_str(raw)
        .with_context(|| format!("failed to parse {path_label} as JSON"))?;
    if let Some(provider) = val
        .get("modelProvider")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        bail!(
            "refusing to run `agy-cli` while {path_label} sets `\"modelProvider\": \"{provider}\"` (this routes requests to BYOK API billing instead of Antigravity account quota). Remove `modelProvider` from {path_label} to use subscription quota, or pass --allow-api-billing explicitly."
        );
    }
    Ok(())
}

#[must_use]
pub fn is_explicit_api_driver(driver: &str) -> bool {
    let low = driver.trim().to_ascii_lowercase();
    low.ends_with("-api") || matches!(low.as_str(), "anthropic" | "openai" | "gemini")
}

/// Fail-closed preflight preventing accidental API-key billing when `--allow-api-billing` is false.
pub fn check_quota_billing_preflight(driver: &str, allow_api_billing: bool) -> Result<()> {
    if allow_api_billing {
        return Ok(());
    }
    if is_explicit_api_driver(driver) {
        bail!(
            "driver `{driver}` bills a pay-per-token API key directly; pass --allow-api-billing explicitly to opt in."
        );
    }
    let low = driver.trim().to_ascii_lowercase();
    if low == "agy-cli" || low == "agy" {
        if let Some(home) = std::env::var_os("HOME") {
            let settings_path = PathBuf::from(home)
                .join(".gemini")
                .join("antigravity-cli")
                .join("settings.json");
            if settings_path.is_file() {
                let raw = fs::read_to_string(&settings_path)
                    .with_context(|| format!("read {}", settings_path.display()))?;
                check_agy_settings_json(&raw, &settings_path.display().to_string())?;
            }
        }
        let mut probe_env: BTreeMap<String, String> = std::env::vars().collect();
        probe_env.remove("GEMINI_API_KEY");
        probe_env.remove("GOOGLE_API_KEY");
        probe_env.remove("GOOGLE_GEMINI_BASE_URL");
        if let Ok(out) = run_command_capture(
            Path::new("agy"),
            &["usage".to_owned()],
            None,
            Some(&probe_env),
            Some(Duration::from_secs(15)),
        ) {
            let combined = format!("{}\n{}", out.stdout, out.stderr).to_ascii_lowercase();
            if combined.contains("not available with a gemini api key")
                || combined.contains("with a gemini api key")
            {
                bail!(
                    "`agy usage` reports BYOK Gemini API key mode; refusing to run without --allow-api-billing."
                );
            }
        }
    }
    Ok(())
}

/// Fail-loud probe matching `autocrank`'s Linux `bwrap` sandbox check.
#[must_use]
pub fn check_bwrap_preflight() -> (bool, String) {
    let args: Vec<String> = [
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
    ]
    .iter()
    .map(|s| (*s).to_owned())
    .collect();

    match run_command_capture(
        Path::new("bwrap"),
        &args,
        None,
        None,
        Some(Duration::from_secs(10)),
    ) {
        Ok(out) if out.exit_code == Some(0) && out.stdout.contains("ok") => {
            (true, "bwrap ok".to_owned())
        }
        Ok(out) => {
            let msg = if !out.stderr.trim().is_empty() {
                out.stderr.trim().to_owned()
            } else {
                format!("bwrap probe exited {:?}", out.exit_code)
            };
            (false, msg)
        }
        Err(err) => (false, format!("bwrap probe error: {err}")),
    }
}

#[must_use]
pub fn compute_file_sha256(path: &Path) -> Option<String> {
    let bytes = fs::read(path).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Some(hex::encode(hasher.finalize()))
}

#[must_use]
pub fn get_git_sha(bin_path: &Path) -> String {
    let probe = fs::canonicalize(bin_path).unwrap_or_else(|_| bin_path.to_path_buf());
    for parent in probe.ancestors().skip(1) {
        if parent.join(".git").exists() {
            let args = vec![
                "-C".to_owned(),
                parent.to_string_lossy().into_owned(),
                "rev-parse".to_owned(),
                "--short=12".to_owned(),
                "HEAD".to_owned(),
            ];
            if let Ok(out) = run_command_capture(Path::new("git"), &args, None, None, None)
                && out.exit_code == Some(0)
            {
                let sha = out.stdout.trim();
                if !sha.is_empty() {
                    return sha.to_owned();
                }
            }
        }
    }
    "unknown".to_owned()
}

fn build_cli_args(item: &BenchmarkItem, ws_dir: &Path, opts: &RunOptions) -> Result<Vec<String>> {
    let mut args = vec!["--root".to_owned(), ws_dir.to_string_lossy().into_owned()];
    match item.surface {
        Surface::CardReferee => {
            let thread = item
                .target
                .thread
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.thread required", item.id))?;
            let claim = item
                .target
                .claim
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.claim required", item.id))?;
            args.extend([
                "referee".to_owned(),
                "run".to_owned(),
                thread.to_owned(),
                claim.to_owned(),
                "--driver".to_owned(),
                opts.driver.clone(),
                "--effort".to_owned(),
                opts.effort.clone(),
                "--json".to_owned(),
            ]);
            if let Some(model) = &opts.model {
                args.extend(["--model".to_owned(), model.clone()]);
            }
            if opts.eval_mode == EvalMode::Off {
                args.push("--no-eval".to_owned());
            }
            if opts.skip_prechecks {
                args.push("--skip-prechecks".to_owned());
            }
        }
        Surface::CardFidelity => {
            let thread = item
                .target
                .thread
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.thread required", item.id))?;
            let claim = item
                .target
                .claim
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.claim required", item.id))?;
            args.extend([
                "referee".to_owned(),
                "fidelity".to_owned(),
                thread.to_owned(),
                claim.to_owned(),
            ]);
            if item.target.against_excerpt {
                args.push("--against-excerpt".to_owned());
            } else if let Some(against) = &item.target.against {
                args.extend(["--against".to_owned(), against.clone()]);
            }
            args.extend([
                "--driver".to_owned(),
                opts.driver.clone(),
                "--effort".to_owned(),
                opts.effort.clone(),
                "--json".to_owned(),
            ]);
            if let Some(model) = &opts.model {
                args.extend(["--model".to_owned(), model.clone()]);
            }
        }
        Surface::SeamAudit => {
            let slug = item
                .target
                .slug
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.slug required", item.id))?;
            args.extend([
                "manuscript".to_owned(),
                "verify".to_owned(),
                slug.to_owned(),
            ]);
            if let Some(path) = &item.target.path {
                args.push(path.clone());
            }
            args.extend([
                "--driver".to_owned(),
                opts.driver.clone(),
                "--effort".to_owned(),
                opts.effort.clone(),
                "--json".to_owned(),
            ]);
            if let Some(model) = &opts.model {
                args.extend(["--model".to_owned(), model.clone()]);
            }
            if opts.skip_prechecks {
                args.push("--skip-prechecks".to_owned());
            }
        }
        Surface::SlotFidelity | Surface::SlotProof => {
            let sub = if item.surface == Surface::SlotFidelity {
                "fidelity"
            } else {
                "audit-proof"
            };
            let slug = item
                .target
                .slug
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.slug required", item.id))?;
            let slot = item
                .target
                .slot
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.slot required", item.id))?;
            args.extend([
                "manuscript".to_owned(),
                sub.to_owned(),
                slug.to_owned(),
                slot.to_owned(),
                "--driver".to_owned(),
                opts.driver.clone(),
                "--effort".to_owned(),
                opts.effort.clone(),
                "--json".to_owned(),
            ]);
            if let Some(model) = &opts.model {
                args.extend(["--model".to_owned(), model.clone()]);
            }
        }
        Surface::TriageS1 => {
            let thread = item
                .target
                .thread
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.thread required", item.id))?;
            let claim = item
                .target
                .claim
                .as_deref()
                .ok_or_else(|| anyhow!("{}: target.claim required", item.id))?;
            args.extend([
                "triage".to_owned(),
                "falsify".to_owned(),
                thread.to_owned(),
                claim.to_owned(),
                "--driver".to_owned(),
                opts.driver.clone(),
                "--effort".to_owned(),
                opts.effort.clone(),
                "--json".to_owned(),
            ]);
            if let Some(model) = &opts.model {
                args.extend(["--model".to_owned(), model.clone()]);
            }
            if opts.eval_mode == EvalMode::Off {
                args.push("--no-eval".to_owned());
            }
            if opts.skip_prechecks {
                args.push("--skip-prechecks".to_owned());
            }
        }
        Surface::TriageS2 | Surface::TriageS3 => {
            bail!(
                "surface `{}` is not yet wired to autocrank CLI",
                item.surface
            );
        }
    }
    Ok(args)
}

fn extract_json_payload(stdout: &str) -> Option<Value> {
    let text = stdout.trim();
    if text.is_empty() {
        return None;
    }
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(text) {
        return Some(Value::Object(map));
    }
    // Fallback: locate final top-level JSON object in case a wrapper printed prelude lines.
    if let Some(idx) = text.rfind("\n{")
        && let Ok(Value::Object(map)) = serde_json::from_str::<Value>(&text[idx + 1..])
    {
        return Some(Value::Object(map));
    }
    None
}

fn load_latest_ledger(ws_dir: &Path) -> Option<Value> {
    let runs_dir = ws_dir.join(".ledger").join("runs");
    if !runs_dir.is_dir() {
        return None;
    }
    let files: Vec<PathBuf> = walk_files_sorted(&runs_dir)
        .ok()?
        .into_iter()
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        })
        .collect();
    let latest = files.last()?;
    let text = fs::read_to_string(latest).ok()?;
    serde_json::from_str(&text).ok()
}

fn tail_chars(s: &str, max_chars: usize) -> String {
    let count = s.chars().count();
    if count <= max_chars {
        s.to_owned()
    } else {
        s.chars().skip(count - max_chars).collect()
    }
}

fn str_field(val: &Value, key: &str) -> Option<String> {
    val.get(key)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|s| !s.is_empty())
}

fn str_array_field(val: &Value, key: &str) -> Vec<String> {
    val.get(key)
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

pub fn run_single_trial(
    item: &BenchmarkItem,
    trial_idx: usize,
    opts: &RunOptions,
    drivers_toml_text: Option<&str>,
) -> Result<TrialRecord> {
    let t0 = Instant::now();
    let tmp = tempfile::Builder::new()
        .prefix(&format!("ac-eval-{}-t{trial_idx}-", item.id))
        .tempdir()?;

    let mat = materialize_item(
        item,
        tmp.path(),
        &MaterializeOptions {
            autocrank_bin: &opts.autocrank_bin,
            variant: opts.variant,
            eval_mode: opts.eval_mode.as_str(),
            max_eval_rounds: opts.max_eval_rounds,
            drivers_toml: drivers_toml_text,
            allow_api_billing: opts.allow_api_billing,
        },
    )?;

    let env_map = build_isolated_env(&mat.config_dir, &mat.spool_dir, opts.allow_api_billing);
    let args = build_cli_args(item, &mat.ws_dir, opts)?;
    let res = run_command_capture(
        &opts.autocrank_bin,
        &args,
        None,
        Some(&env_map),
        Some(Duration::from_secs(opts.timeout_secs)),
    )?;
    let wall_ms = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);

    if res.timed_out {
        let score = score_trial(
            item,
            &ScoreInput {
                status: "timeout",
                ..ScoreInput::default()
            },
        )?;
        return Ok(TrialRecord {
            item_id: item.id.clone(),
            surface: item.surface,
            split: item.split,
            subtype: item.subtype.clone(),
            is_negative_control: item.is_negative_control,
            variant: opts.variant,
            trial: trial_idx,
            status: "timeout".to_owned(),
            exit_code: None,
            wall_ms,
            verdict: None,
            reviewer: None,
            driver: Some(opts.driver.clone()),
            model: opts.model.clone(),
            effort: Some(opts.effort.clone()),
            notes: String::new(),
            witness: None,
            unanchored_quote: false,
            proof_audit: None,
            check_audit: None,
            excerpt_coverage: None,
            eval_runtime_backend: None,
            eval_runs_count: 0,
            eval_runs: Vec::new(),
            truncated_items_count: 0,
            policy_flags: Vec::new(),
            warnings: Vec::new(),
            tokens: TokenUsage::default(),
            error: Some(format!("subprocess timed out after {}s", opts.timeout_secs)),
            stdout_tail: Some(tail_chars(&res.stdout, 2000)),
            stderr_tail: tail_chars(&res.stderr, 2000),
            score,
        });
    }

    let payload = extract_json_payload(&res.stdout);
    let ledger = load_latest_ledger(&mat.ws_dir);
    let empty_obj = Value::Object(serde_json::Map::new());

    let slot_row = if matches!(item.surface, Surface::SlotFidelity | Surface::SlotProof) {
        payload
            .as_ref()
            .and_then(|p| p.get("results"))
            .and_then(Value::as_array)
            .and_then(|rows| rows.first())
            .filter(|r| r.is_object())
    } else {
        None
    };

    let src = slot_row.or(payload.as_ref()).unwrap_or(&empty_obj);
    let verdict = str_field(src, "verdict");
    let blocked_pre = payload
        .as_ref()
        .and_then(|p| p.get("blocked_by_precheck"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let reviewer = str_field(src, "reviewer")
        .or_else(|| payload.as_ref().and_then(|p| str_field(p, "reviewer")));

    let status = if blocked_pre
        || matches!(
            reviewer.as_deref(),
            Some("precheck:deterministic" | "precheck:manuscript")
        ) {
        "precheck_blocked"
    } else if verdict.is_some() {
        "ok"
    } else if ledger
        .as_ref()
        .and_then(|l| l.get("raw_outcome"))
        .and_then(Value::as_str)
        .is_some_and(|s| s.eq_ignore_ascii_case("parse_error"))
    {
        "parse_error"
    } else {
        "error"
    };

    let requests = src.get("requests").and_then(Value::as_array).or_else(|| {
        ledger
            .as_ref()
            .and_then(|l| l.get("requests"))
            .and_then(Value::as_array)
    });
    let mut tokens = TokenUsage::default();
    if let Some(reqs) = requests {
        for r in reqs {
            tokens.input += r.get("input_tokens").and_then(Value::as_u64).unwrap_or(0);
            tokens.cache_write += r
                .get("cache_write_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            tokens.cache_read += r
                .get("cache_read_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            tokens.output += r.get("output_tokens").and_then(Value::as_u64).unwrap_or(0);
        }
    }

    let notes = str_field(src, "notes")
        .or_else(|| str_field(src, "summary"))
        .unwrap_or_default();
    let witness = str_field(src, "witness");
    let unanchored_quote = src
        .get("unanchored_quote")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let proof_audit = str_field(src, "proof_audit");
    let check_audit = str_field(src, "check_audit");
    let excerpt_coverage = str_field(src, "excerpt_coverage");
    let eval_runtime_backend = str_field(src, "eval_runtime_backend");
    let eval_runs: Vec<Value> = src
        .get("eval_runs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let eval_runs_count = eval_runs.len();
    let truncated_items_count = src
        .get("truncated_items")
        .and_then(Value::as_array)
        .map_or(0, Vec::len);
    let mut policy_flags = str_array_field(src, "policy_flags");
    if policy_flags.is_empty()
        && let Some(l) = ledger.as_ref()
    {
        policy_flags = str_array_field(l, "policy_flags");
    }
    let warnings = str_array_field(src, "warnings");
    let reported_wall_ms = src
        .get("wall_ms")
        .and_then(Value::as_u64)
        .filter(|&w| w > 0)
        .unwrap_or(wall_ms);

    let score = score_trial(
        item,
        &ScoreInput {
            status,
            verdict: verdict.as_deref(),
            notes: &notes,
            witness: witness.as_deref(),
            policy_flags: &policy_flags,
            unanchored_quote,
            proof_audit: proof_audit.as_deref(),
            check_audit: check_audit.as_deref(),
            excerpt_coverage: excerpt_coverage.as_deref(),
        },
    )?;

    Ok(TrialRecord {
        item_id: item.id.clone(),
        surface: item.surface,
        split: item.split,
        subtype: item.subtype.clone(),
        is_negative_control: item.is_negative_control,
        variant: opts.variant,
        trial: trial_idx,
        status: status.to_owned(),
        exit_code: res.exit_code,
        wall_ms: reported_wall_ms,
        verdict,
        reviewer,
        driver: str_field(src, "driver").or_else(|| Some(opts.driver.clone())),
        model: str_field(src, "model").or_else(|| opts.model.clone()),
        effort: str_field(src, "effort").or_else(|| Some(opts.effort.clone())),
        notes,
        witness,
        unanchored_quote,
        proof_audit,
        check_audit,
        excerpt_coverage,
        eval_runtime_backend,
        eval_runs_count,
        eval_runs,
        truncated_items_count,
        policy_flags,
        warnings,
        tokens,
        error: None,
        stdout_tail: None,
        stderr_tail: tail_chars(&res.stderr, 2000),
        score,
    })
}

#[must_use]
pub fn summarize_results(records: &[TrialRecord]) -> RunSummary {
    let mut by_item: BTreeMap<String, Vec<&TrialRecord>> = BTreeMap::new();
    let mut status_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut policy_flag_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_tokens = TokenUsage::default();
    let mut total_wall_ms = 0u64;

    for rec in records {
        by_item.entry(rec.item_id.clone()).or_default().push(rec);
        *status_counts.entry(rec.status.clone()).or_insert(0) += 1;
        for flag in &rec.policy_flags {
            *policy_flag_counts.entry(flag.clone()).or_insert(0) += 1;
        }
        total_tokens.input += rec.tokens.input;
        total_tokens.cache_write += rec.tokens.cache_write;
        total_tokens.cache_read += rec.tokens.cache_read;
        total_tokens.output += rec.tokens.output;
        total_wall_ms += rec.wall_ms;
    }

    let mut buggy_majority = 0usize;
    let mut buggy_abstain_majority = 0usize;
    let mut buggy_n = 0usize;
    let mut ctrl_fp_majority = 0usize;
    let mut ctrl_abstain_majority = 0usize;
    let mut ctrl_n = 0usize;
    let mut overall_majority = 0usize;
    let mut overall_n = 0usize;
    let mut per_item = BTreeMap::new();

    for (item_id, mut item_recs) in by_item {
        item_recs.sort_by_key(|r| r.trial);
        let sample = item_recs[0];
        let successes: Vec<bool> = item_recs.iter().map(|r| r.score.primary_correct).collect();
        let agg = summarize_item_trials(&successes);
        let fps: Vec<bool> = item_recs.iter().map(|r| r.score.false_positive).collect();
        let fp_agg = summarize_item_trials(&fps);
        let abstains: Vec<bool> = item_recs.iter().map(|r| r.score.abstained).collect();
        let abs_agg = summarize_item_trials(&abstains);
        let verdicts = item_recs.iter().map(|r| r.verdict.clone()).collect();
        let statuses = item_recs.iter().map(|r| r.status.clone()).collect();

        overall_n += 1;
        if agg.majority {
            overall_majority += 1;
        }
        if matches!(
            sample.surface,
            Surface::CardReferee | Surface::SlotProof | Surface::SeamAudit | Surface::TriageS1
        ) {
            if sample.is_negative_control {
                ctrl_n += 1;
                if fp_agg.majority {
                    ctrl_fp_majority += 1;
                }
                if abs_agg.majority {
                    ctrl_abstain_majority += 1;
                }
            } else {
                buggy_n += 1;
                if agg.majority {
                    buggy_majority += 1;
                }
                if abs_agg.majority {
                    buggy_abstain_majority += 1;
                }
            }
        }

        per_item.insert(
            item_id,
            PerItemSummary {
                surface: sample.surface,
                split: sample.split,
                subtype: sample.subtype.clone(),
                is_negative_control: sample.is_negative_control,
                agg,
                fp_mean: fp_agg.mean,
                fp_majority: fp_agg.majority,
                abstain_majority: abs_agg.majority,
                verdicts,
                statuses,
            },
        );
    }

    RunSummary {
        items: overall_n,
        trials: records.len(),
        overall_majority: wilson_ci(overall_majority, overall_n, DEFAULT_Z_95),
        buggy_catch_majority: wilson_ci(buggy_majority, buggy_n, DEFAULT_Z_95),
        control_fpr_majority: wilson_ci(ctrl_fp_majority, ctrl_n, DEFAULT_Z_95),
        buggy_abstain_majority: (buggy_n > 0)
            .then(|| wilson_ci(buggy_abstain_majority, buggy_n, DEFAULT_Z_95)),
        control_abstain_majority: (ctrl_n > 0)
            .then(|| wilson_ci(ctrl_abstain_majority, ctrl_n, DEFAULT_Z_95)),
        status_counts,
        policy_flag_counts,
        total_tokens,
        total_wall_ms,
        per_item,
    }
}

pub fn run_suite(opts: &RunOptions) -> Result<RunSummary> {
    if opts.k == 0 {
        bail!("--k must be >= 1");
    }
    check_quota_billing_preflight(&opts.driver, opts.allow_api_billing)?;
    let autocrank_bin = fs::canonicalize(&opts.autocrank_bin).with_context(|| {
        format!(
            "autocrank binary not found: {}",
            opts.autocrank_bin.display()
        )
    })?;
    if !autocrank_bin.is_file() {
        bail!(
            "autocrank binary is not a file: {}",
            autocrank_bin.display()
        );
    }

    if opts.eval_mode == EvalMode::Auto && !opts.allow_no_sandbox {
        let (ok, msg) = check_bwrap_preflight();
        if !ok {
            bail!(
                "--eval-mode auto preflight failed ({msg}). Re-run outside a nested sandbox, pass --eval-mode off, or pass --allow-no-sandbox."
            );
        }
    }

    let corpus_root = fs::canonicalize(&opts.corpus)
        .with_context(|| format!("corpus directory not found: {}", opts.corpus.display()))?;
    let mut items = discover_items(
        &corpus_root,
        &DiscoveryFilter {
            suites: opts.suites.clone(),
            splits: opts.splits.clone(),
            surfaces: opts.surfaces.clone(),
            ids: opts.ids.clone(),
            include_smoke: opts.include_smoke || opts.ids.as_ref().is_some_and(|s| !s.is_empty()),
        },
    )?;
    if opts.variant == Variant::AlphaRename {
        items.retain(|it| it.has_alpha_rename_variant);
    }
    if items.is_empty() {
        bail!("zero items matched filters");
    }

    let drivers_toml_text = opts
        .drivers_toml
        .as_ref()
        .map(|p| fs::read_to_string(p).with_context(|| format!("read {}", p.display())))
        .transpose()?;

    fs::create_dir_all(&opts.out_dir)
        .with_context(|| format!("create out_dir {}", opts.out_dir.display()))?;
    let out_dir = fs::canonicalize(&opts.out_dir)?;

    // Snapshot the compiled binary into a run-local tempdir so concurrent rebuilds in the
    // sibling autocrank repository cannot mutate the binary mid-sweep.
    let bin_pin_dir = tempfile::Builder::new().prefix("ac-eval-bin-").tempdir()?;
    let pinned_bin = bin_pin_dir.path().join("autocrank");
    fs::copy(&autocrank_bin, &pinned_bin).with_context(|| {
        format!(
            "snapshot autocrank binary {} -> {}",
            autocrank_bin.display(),
            pinned_bin.display()
        )
    })?;
    let bin_sha256 = compute_file_sha256(&pinned_bin);

    let mut effective_opts = opts.clone();
    effective_opts.autocrank_bin = pinned_bin;

    let meta = RunMeta {
        started_at: Utc::now().to_rfc3339(),
        autocrank_bin: autocrank_bin.to_string_lossy().into_owned(),
        autocrank_git_sha: get_git_sha(&autocrank_bin),
        autocrank_bin_sha256: bin_sha256,
        driver: opts.driver.clone(),
        model: opts.model.clone(),
        effort: opts.effort.clone(),
        eval_mode: opts.eval_mode,
        max_eval_rounds: opts.max_eval_rounds,
        variant: opts.variant,
        k: opts.k,
        item_ids: items.iter().map(|it| it.id.clone()).collect(),
    };
    fs::write(
        out_dir.join("meta.json"),
        format!("{}\n", serde_json::to_string_pretty(&meta)?),
    )?;

    let results_path = out_dir.join("results.jsonl");
    let mut prior_by_key: BTreeMap<(String, usize), TrialRecord> = BTreeMap::new();
    if opts.resume && results_path.is_file() {
        let existing = File::open(&results_path)
            .with_context(|| format!("open existing {}", results_path.display()))?;
        for line in BufReader::new(existing).lines() {
            let line = line?;
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(rec) = serde_json::from_str::<TrialRecord>(trimmed) {
                prior_by_key.insert((rec.item_id.clone(), rec.trial), rec);
            }
        }
    }

    let mut pending: VecDeque<(usize, usize)> = VecDeque::new();
    for (idx, item) in items.iter().enumerate() {
        for t in 1..=opts.k {
            if let Some(prev) = prior_by_key.get(&(item.id.clone(), t))
                && matches!(prev.status.as_str(), "ok" | "precheck_blocked")
            {
                continue;
            }
            pending.push_back((idx, t));
        }
    }

    if !opts.resume {
        prior_by_key.clear();
    }

    let results_file = if opts.resume && results_path.is_file() {
        OpenOptions::new().append(true).open(&results_path)?
    } else {
        File::create(&results_path)?
    };
    let writer = Mutex::new(BufWriter::new(results_file));
    let queue = Mutex::new(pending);
    let collected: Mutex<BTreeMap<(String, usize), TrialRecord>> = Mutex::new(prior_by_key);
    let first_err: Mutex<Option<anyhow::Error>> = Mutex::new(None);
    let worker_count = opts.jobs.max(1).min(items.len() * opts.k).max(1);

    thread::scope(|s| {
        for _ in 0..worker_count {
            s.spawn(|| {
                loop {
                    if first_err.lock().map(|g| g.is_some()).unwrap_or(true) {
                        break;
                    }
                    let next = queue.lock().ok().and_then(|mut q| q.pop_front());
                    let Some((idx, t)) = next else {
                        break;
                    };
                    let item = &items[idx];
                    match run_single_trial(item, t, &effective_opts, drivers_toml_text.as_deref()) {
                        Ok(rec) => {
                            let line = match serde_json::to_string(&rec) {
                                Ok(s) => s,
                                Err(e) => {
                                    if let Ok(mut err_slot) = first_err.lock() {
                                        err_slot.get_or_insert_with(|| e.into());
                                    }
                                    break;
                                }
                            };
                            let ok_tag = if rec.score.primary_correct {
                                "OK"
                            } else {
                                "MISS"
                            };
                            if let Ok(mut w) = writer.lock() {
                                if let Err(e) = writeln!(w, "{line}").and_then(|()| w.flush())
                                    && let Ok(mut err_slot) = first_err.lock()
                                {
                                    err_slot.get_or_insert_with(|| e.into());
                                    break;
                                }
                                println!(
                                    "[{ok_tag}] {} (trial {t}/{}): status={} verdict={} wall={}ms",
                                    item.id,
                                    opts.k,
                                    rec.status,
                                    rec.verdict.as_deref().unwrap_or("None"),
                                    rec.wall_ms
                                );
                            }
                            if let Ok(mut map) = collected.lock() {
                                map.insert((rec.item_id.clone(), rec.trial), rec);
                            }
                        }
                        Err(e) => {
                            if let Ok(mut err_slot) = first_err.lock() {
                                err_slot.get_or_insert(e);
                            }
                            break;
                        }
                    }
                }
            });
        }
    });

    if let Some(err) = first_err.into_inner().ok().flatten() {
        return Err(err);
    }

    let final_map = collected
        .into_inner()
        .map_err(|_| anyhow!("trial collector mutex poisoned"))?;
    let records: Vec<TrialRecord> = final_map.into_values().collect();
    let summary = summarize_results(&records);
    fs::write(
        out_dir.join("summary.json"),
        format!("{}\n", serde_json::to_string_pretty(&summary)?),
    )?;
    println!(
        "\nSummary ({} items, {} trials): overall={}",
        summary.items,
        summary.trials,
        summary.overall_majority.format_pct()
    );
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn agy_settings_guard_blocks_byok_provider_and_allows_quota_defaults() {
        assert!(check_agy_settings_json("{}", "settings.json").is_ok());
        assert!(check_agy_settings_json(r#"{"modelProvider": ""}"#, "settings.json").is_ok());
        assert!(check_agy_settings_json(r#"{"modelProvider": null}"#, "settings.json").is_ok());
        let err = check_agy_settings_json(r#"{"modelProvider": "gemini"}"#, "settings.json")
            .expect_err("must reject BYOK modelProvider");
        assert!(err.to_string().contains("--allow-api-billing"));
    }

    #[test]
    fn explicit_api_driver_detection_is_accurate() {
        assert!(is_explicit_api_driver("gemini-api"));
        assert!(is_explicit_api_driver("anthropic-api"));
        assert!(is_explicit_api_driver("openai-api"));
        assert!(!is_explicit_api_driver("agy-cli"));
        assert!(!is_explicit_api_driver("claude-code"));
        assert!(!is_explicit_api_driver("mock-ok"));
    }
}
