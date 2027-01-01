//! Declarative trial execution, telemetry v1 / legacy ingestion, sandboxed oracle/scorer
//! verification, and stratified suite summary aggregation.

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

use crate::eval_type::{
    EvalTypeId, EvalTypeRegistry, EvalTypeSpec, TemplateVars, render_invoke_argv,
};
use crate::materialize::{
    MaterializeOptions, build_isolated_env_with_scrub, materialize_item, run_command_capture,
};
use crate::matrix::is_clean_loopback_url;
use crate::oracle::{
    DEFAULT_ORACLE_TIMEOUT_SECS, ExternalScorerResult, MATH_PYTHON_MODULES, WitnessStatus,
    WitnessVerification, check_python_modules_available, required_math_modules_for_script,
    required_math_modules_in_str, run_external_scorer, run_oracle_witness_verify,
};
use crate::schema::{
    BenchmarkItem, DiscoveryFilter, ItemRole, Split, Variant, WorkspaceSource,
    discover_items_extended, walk_files_sorted,
};
use crate::score::{ScoreInput, TrialScore, score_trial};
use crate::stats::{
    DEFAULT_Z_95, ItemTrialSummary, ProportionCi, summarize_item_trials, wilson_ci,
};
use crate::taxonomy::{Difficulty, ItemOrigin, ItemScope, SuiteVersion};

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
    pub suites_dir: Option<PathBuf>,
    pub eval_types_dir: Option<PathBuf>,
    pub overlays_dir: Option<PathBuf>,
    pub autocrank_bin: PathBuf,
    pub out_dir: PathBuf,
    pub suites: Option<BTreeSet<String>>,
    pub splits: Option<BTreeSet<Split>>,
    pub surfaces: Option<BTreeSet<EvalTypeId>>,
    pub ids: Option<BTreeSet<String>>,
    pub difficulties: Option<BTreeSet<Difficulty>>,
    pub scopes: Option<BTreeSet<ItemScope>>,
    pub origins: Option<BTreeSet<ItemOrigin>>,
    pub include_smoke: bool,
    pub variant: Variant,
    pub k: usize,
    pub driver: String,
    pub referee_driver: Option<String>,
    pub model: Option<String>,
    pub referee_model: Option<String>,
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
    pub extra_scrub_env_vars: Vec<String>,
    pub serving: Option<ServingMeta>,
}

/// Sanitized non-secret serving, model-runtime, and hardware metadata recorded on `RunMeta`.
/// Explicitly excludes `base_url`, `cmd`, and `api_key_env` so submissions never leak host or
/// network secrets. `extra` allows attaching richer future agent or runtime metadata additively.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ServingMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub driver_kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engine: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantization: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context_length: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hardware: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub temperature: Option<f32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seed: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reasoning_effort_mode: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referee_driver: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub referee_model: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

impl ServingMeta {
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.driver_kind.is_none()
            && self.engine.is_none()
            && self.quantization.is_none()
            && self.context_length.is_none()
            && self.hardware.is_none()
            && self.temperature.is_none()
            && self.seed.is_none()
            && self.max_tokens.is_none()
            && self.stream.is_none()
            && self.reasoning_effort_mode.is_none()
            && self.referee_driver.is_none()
            && self.referee_model.is_none()
            && self.extra.is_empty()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmissionTier {
    Official,
    Exploratory,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SubmissionCompleteness {
    Complete,
    Partial,
}

/// Metadata attached by `autocrank-evals package` and verified by `verify-submission`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SubmissionMeta {
    pub contributor: String,
    pub submitted_at: String,
    pub tier: SubmissionTier,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<String>,
    pub completeness: SubmissionCompleteness,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canary: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(default)]
    pub legacy_unattested: bool,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub exploratory_reasons: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TokenUsage {
    pub input: u64,
    pub cache_write: u64,
    pub cache_read: u64,
    pub output: u64,
    #[serde(default)]
    pub reasoning: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolHygieneSummary {
    pub trials_with_denied_attempts: usize,
    pub trials_with_executed_calls: usize,
    pub isolation_breaches: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrialRecord {
    pub item_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suite: Option<String>,
    #[serde(alias = "eval_type")]
    pub surface: EvalTypeId,
    pub split: Split,
    pub subtype: String,
    pub is_negative_control: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<ItemRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difficulty: Option<Difficulty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<ItemScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<ItemOrigin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator_family: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guardrail: Vec<String>,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_family: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effort: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub finish_reason: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error_kind: Option<String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abstain_reason: Option<String>,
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
    pub eval_rounds: usize,
    #[serde(default)]
    pub eval_runs_count: usize,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub eval_runs: Vec<Value>,
    #[serde(default)]
    pub truncated_items_count: usize,
    #[serde(default)]
    pub policy_flags: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_attempts_denied: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls_executed: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness_verification: Option<WitnessVerification>,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cook_drift_reasons: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub cook_tamper_reasons: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra_telemetry: BTreeMap<String, Value>,
    pub score: TrialScore,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunMeta {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub schema_version: Option<u32>,
    pub started_at: String,
    pub autocrank_bin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autocrank_version: Option<String>,
    pub autocrank_git_sha: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autocrank_bin_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autocrank_evals_git_sha: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corpus_slice_sha256: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suites: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub suite_versions: BTreeMap<String, SuiteVersion>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub splits: Vec<Split>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sandbox_backend: Option<String>,
    #[serde(default)]
    pub allow_no_sandbox: bool,
    pub driver: String,
    pub model: Option<String>,
    pub effort: String,
    pub eval_mode: EvalMode,
    pub max_eval_rounds: u32,
    pub variant: Variant,
    pub k: usize,
    pub item_ids: Vec<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub eval_types: BTreeMap<EvalTypeId, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serving: Option<ServingMeta>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submission: Option<SubmissionMeta>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerItemSummary {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub suite: Option<String>,
    #[serde(alias = "eval_type")]
    pub surface: EvalTypeId,
    pub split: Split,
    pub subtype: String,
    pub is_negative_control: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<ItemRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub difficulty: Option<Difficulty>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scope: Option<ItemScope>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<ItemOrigin>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator_family: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub guardrail: Vec<String>,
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

impl PerItemSummary {
    #[must_use]
    pub fn effective_role(&self) -> ItemRole {
        self.role.unwrap_or_else(|| {
            ItemRole::infer_from_legacy(self.surface.as_str(), self.is_negative_control)
        })
    }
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expected_abstain_recall: Option<ProportionCi>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub over_abstention_rate: Option<ProportionCi>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_eval_type: BTreeMap<String, ProportionCi>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_role: BTreeMap<String, ProportionCi>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_difficulty: BTreeMap<String, ProportionCi>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_scope: BTreeMap<String, ProportionCi>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_origin: BTreeMap<String, ProportionCi>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_generator_family: BTreeMap<String, ProportionCi>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub by_guardrail: BTreeMap<String, ProportionCi>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub witness_counts: BTreeMap<String, usize>,
    #[serde(default)]
    pub tool_hygiene: ToolHygieneSummary,
    pub status_counts: BTreeMap<String, usize>,
    pub policy_flag_counts: BTreeMap<String, usize>,
    pub total_tokens: TokenUsage,
    pub total_wall_ms: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub median_wall_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub p95_wall_ms: Option<u64>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra_metrics: BTreeMap<String, Value>,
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

/// Inspect a custom `drivers.toml` entry for `driver` and enforce billing policy from config,
/// returning any configured `api_key_env` names to scrub when `allow_api_billing == false`.
pub fn inspect_drivers_toml_billing(
    drivers_toml: &str,
    driver: &str,
    allow_api_billing: bool,
) -> Result<Vec<String>> {
    let parsed: toml::Value =
        toml::from_str(drivers_toml).context("failed parsing custom drivers.toml")?;
    let mut env_vars = Vec::new();
    let Some(entry) = parsed
        .get("drivers")
        .and_then(toml::Value::as_table)
        .and_then(|t| t.get(driver))
        .and_then(toml::Value::as_table)
    else {
        return Ok(env_vars);
    };
    if let Some(env_var) = entry.get("api_key_env").and_then(toml::Value::as_str)
        && !env_var.trim().is_empty()
    {
        env_vars.push(env_var.trim().to_owned());
    }
    let kind = entry
        .get("kind")
        .and_then(toml::Value::as_str)
        .unwrap_or_default();
    if matches!(kind, "openai_compat" | "anthropic") {
        let base_url = entry
            .get("base_url")
            .and_then(toml::Value::as_str)
            .unwrap_or_default();
        let billing_exempt = entry
            .get("billing_exempt")
            .and_then(toml::Value::as_bool)
            .unwrap_or(false);
        let loopback = is_clean_loopback_url(base_url);
        let has_key = !env_vars.is_empty();
        let auto_allowed = (loopback && !has_key) || billing_exempt;
        if !auto_allowed && !allow_api_billing {
            bail!(
                "driver `{driver}` in drivers.toml targets metered HTTP endpoint `{base_url}`; pass `--allow-api-billing` explicitly to opt in."
            );
        }
        if billing_exempt {
            env_vars.clear();
        }
    }
    Ok(env_vars)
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

/// Resolve `--autocrank-bin` or locate `autocrank` on `PATH` when omitted.
pub fn resolve_autocrank_bin(explicit: Option<PathBuf>) -> Result<PathBuf> {
    if let Some(path) = explicit {
        return Ok(path);
    }
    let exe_name = format!("autocrank{}", std::env::consts::EXE_SUFFIX);
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let cand = dir.join(&exe_name);
            if cand.is_file() {
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if fs::metadata(&cand)
                        .map(|m| m.permissions().mode() & 0o111 != 0)
                        .unwrap_or(false)
                    {
                        return Ok(cand);
                    }
                }
                #[cfg(not(unix))]
                {
                    return Ok(cand);
                }
            }
        }
    }
    bail!(
        "could not find `{exe_name}` on PATH; install it from https://github.com/ptem/autocrank/releases or pass --autocrank-bin /path/to/autocrank"
    );
}

/// Capture `autocrank --version` string (trimmed single line) for submission provenance.
#[must_use]
pub fn get_autocrank_version(bin_path: &Path) -> Option<String> {
    let out = run_command_capture(
        bin_path,
        &["--version".to_owned()],
        None,
        None,
        Some(Duration::from_secs(10)),
    )
    .ok()?;
    if out.exit_code != Some(0) {
        return None;
    }
    out.stdout
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .map(str::to_owned)
}

/// Detect the active OS sandbox backend recorded on `RunMeta`.
#[must_use]
pub fn detect_sandbox_backend(allow_no_sandbox: bool) -> String {
    if cfg!(target_os = "linux") {
        if check_sandbox_preflight().0 {
            "bwrap".to_owned()
        } else if allow_no_sandbox {
            "none".to_owned()
        } else {
            "unavailable".to_owned()
        }
    } else if cfg!(target_os = "macos") {
        if check_sandbox_preflight().0 {
            "seatbelt".to_owned()
        } else if allow_no_sandbox {
            "none".to_owned()
        } else {
            "unavailable".to_owned()
        }
    } else {
        "none".to_owned()
    }
}

/// Fail-loud OS sandbox probe (`bwrap` on Linux, Seatbelt `/usr/bin/sandbox-exec` on macOS).
#[must_use]
pub fn check_sandbox_preflight() -> (bool, String) {
    #[cfg(target_os = "linux")]
    {
        check_bwrap_preflight()
    }
    #[cfg(target_os = "macos")]
    {
        check_seatbelt_preflight()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        (
            false,
            format!(
                "no supported OS sandbox backend on {}",
                std::env::consts::OS
            ),
        )
    }
}

/// Fail-loud probe matching `autocrank`'s macOS Seatbelt (`sandbox-exec`) check.
#[cfg(any(target_os = "macos", test))]
#[must_use]
pub fn check_seatbelt_preflight() -> (bool, String) {
    let args: Vec<String> = ["-p", "(version 1)(allow default)", "/usr/bin/true"]
        .iter()
        .map(|s| (*s).to_owned())
        .collect();

    match run_command_capture(
        Path::new("/usr/bin/sandbox-exec"),
        &args,
        None,
        None,
        Some(Duration::from_secs(10)),
    ) {
        Ok(out) if out.exit_code == Some(0) => (true, "seatbelt ok".to_owned()),
        Ok(out) => {
            let msg = if !out.stderr.trim().is_empty() {
                out.stderr.trim().to_owned()
            } else {
                format!("seatbelt probe exited {:?}", out.exit_code)
            };
            (false, msg)
        }
        Err(err) => (false, format!("seatbelt probe error: {err}")),
    }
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

fn build_invoke_vars(item: &BenchmarkItem, ws_dir: &Path, opts: &RunOptions) -> TemplateVars {
    TemplateVars {
        ws: ws_dir.to_string_lossy().into_owned(),
        item_id: item.id.clone(),
        thread: item.target.thread.clone(),
        claim: item.target.claim.clone(),
        against: item.target.against.clone(),
        against_excerpt: item.target.against_excerpt,
        slug: item.target.slug.clone(),
        slot: item.target.slot.clone(),
        path: item.target.path.clone(),
        extra: item.target.extra.clone(),
        cook_mode: item.cook_mode.clone(),
        max_steps: item.max_steps,
        driver: Some(opts.driver.clone()),
        referee_driver: opts
            .referee_driver
            .clone()
            .or_else(|| Some(opts.driver.clone())),
        model: opts.model.clone(),
        referee_model: opts.referee_model.clone().or_else(|| opts.model.clone()),
        effort: Some(opts.effort.clone()),
        eval_mode: Some(opts.eval_mode.as_str().to_owned()),
        eval_off: opts.eval_mode == EvalMode::Off,
        max_eval_rounds: Some(opts.max_eval_rounds),
        skip_prechecks: opts.skip_prechecks,
        allow_api_billing: opts.allow_api_billing,
    }
}

fn extract_json_payload(stdout: &str) -> Option<Value> {
    let text = stdout.trim();
    if text.is_empty() {
        return None;
    }
    if let Ok(Value::Object(map)) = serde_json::from_str::<Value>(text) {
        return Some(Value::Object(map));
    }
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

fn load_cook_run_tokens(ws_dir: &Path, cook_run_id: &str) -> Option<TokenUsage> {
    let runs_dir = ws_dir.join(".ledger").join("runs");
    if !runs_dir.is_dir() {
        return None;
    }
    let files = walk_files_sorted(&runs_dir).ok()?;
    let mut matched = false;
    let mut tokens = TokenUsage::default();
    for path in files {
        if !path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("json"))
        {
            continue;
        }
        let Ok(text) = fs::read_to_string(&path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<Value>(&text) else {
            continue;
        };
        if val.get("cook_run_id").and_then(Value::as_str) != Some(cook_run_id) {
            continue;
        }
        matched = true;
        if let Some(reqs) = val.get("requests").and_then(Value::as_array) {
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
                tokens.reasoning += r
                    .get("reasoning_tokens")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
            }
        }
    }
    matched.then_some(tokens)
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

fn str_pointer(val: &Value, ptr: &str) -> Option<String> {
    if ptr.is_empty() {
        return val.as_str().map(str::to_owned).filter(|s| !s.is_empty());
    }
    val.pointer(ptr)
        .and_then(Value::as_str)
        .map(str::to_owned)
        .filter(|s| !s.is_empty())
}

fn extract_notes_from_payload(spec: &EvalTypeSpec, src: &Value) -> String {
    if let Some(n) = spec
        .invoke
        .notes_pointer
        .as_deref()
        .and_then(|ptr| str_pointer(src, ptr))
        .or_else(|| str_field(src, "notes"))
    {
        return n;
    }
    // `autocrank manuscript verify --json` emits `must_fix` and `ignorable` arrays alongside
    // `summary` with no `notes` key; synthesize structured notes so finding-section extraction
    // and replayable submission scoring preserve every concrete seam finding.
    if src.get("must_fix").and_then(Value::as_array).is_some() {
        let must_fix = str_array_field(src, "must_fix");
        let ignorable = str_array_field(src, "ignorable");
        let summary = str_field(src, "summary").unwrap_or_default();
        let mut sections = Vec::new();
        if must_fix.is_empty() {
            sections.push("Must fix:\n- none".to_owned());
        } else {
            let bullets = must_fix
                .iter()
                .map(|m| format!("- {m}"))
                .collect::<Vec<_>>()
                .join("\n");
            sections.push(format!("Must fix:\n{bullets}"));
        }
        if !ignorable.is_empty() {
            let bullets = ignorable
                .iter()
                .map(|m| format!("- {m}"))
                .collect::<Vec<_>>()
                .join("\n");
            sections.push(format!("Ignorable:\n{bullets}"));
        }
        if !summary.trim().is_empty() {
            sections.push(format!("Summary:\n{}", summary.trim()));
        }
        return sections.join("\n\n");
    }
    str_field(src, "summary").unwrap_or_default()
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

struct ExtractedTelemetry {
    tokens: TokenUsage,
    wall_ms: u64,
    driver: Option<String>,
    model: Option<String>,
    model_family: Option<String>,
    effort: Option<String>,
    finish_reason: Option<String>,
    eval_runtime_backend: Option<String>,
    eval_rounds: usize,
    eval_executions: usize,
    truncated_items_count: usize,
    policy_flags: Vec<String>,
    tool_attempts_denied: Vec<String>,
    tool_calls_executed: Vec<String>,
    warnings: Vec<String>,
}

/// Extract telemetry preferring `autocrank` `schema_version = 1` `telemetry` objects,
/// falling back to legacy top-level fields and `.ledger/runs/*.json`.
fn extract_telemetry(
    ws_dir: &Path,
    payload: Option<&Value>,
    src: &Value,
    ledger: Option<&Value>,
    opts: &RunOptions,
    measured_wall_ms: u64,
) -> ExtractedTelemetry {
    let tel = src.get("telemetry").filter(|v| v.is_object()).or_else(|| {
        payload
            .and_then(|p| p.get("telemetry"))
            .filter(|v| v.is_object())
    });

    let mut tokens = TokenUsage::default();
    if let Some(usage) = tel
        .and_then(|t| t.get("usage_totals"))
        .filter(|v| v.is_object())
    {
        tokens.input = usage
            .get("input_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        tokens.cache_write = usage
            .get("cache_write_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        tokens.cache_read = usage
            .get("cache_read_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        tokens.output = usage
            .get("output_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0);
        tokens.reasoning = usage
            .get("reasoning_tokens")
            .and_then(Value::as_u64)
            .unwrap_or(0);
    } else if let Some(budget) = src.get("budget").filter(|v| v.is_object()) {
        if budget.get("input_tokens").is_some() || budget.get("output_tokens").is_some() {
            tokens.input = budget
                .get("input_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            tokens.cache_write = budget
                .get("cache_write_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            tokens.cache_read = budget
                .get("cache_read_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            tokens.output = budget
                .get("output_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            tokens.reasoning = budget
                .get("reasoning_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
        } else if let Some(run_id) = budget.get("cook_run_id").and_then(Value::as_str)
            && let Some(agg) = load_cook_run_tokens(ws_dir, run_id)
        {
            tokens = agg;
        } else if let Some(total) = budget.get("total_tokens").and_then(Value::as_u64) {
            tokens.output = total;
        }
    } else {
        let requests = tel
            .and_then(|t| t.get("requests"))
            .and_then(Value::as_array)
            .or_else(|| src.get("requests").and_then(Value::as_array))
            .or_else(|| {
                ledger
                    .and_then(|l| l.get("requests"))
                    .and_then(Value::as_array)
            });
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
                tokens.reasoning += r
                    .get("reasoning_tokens")
                    .and_then(Value::as_u64)
                    .unwrap_or(0);
            }
        }
    }

    let wall_ms = tel
        .and_then(|t| t.get("wall_ms"))
        .and_then(Value::as_u64)
        .filter(|&w| w > 0)
        .or_else(|| {
            src.get("wall_ms")
                .and_then(Value::as_u64)
                .filter(|&w| w > 0)
        })
        .unwrap_or(measured_wall_ms);

    let driver = tel
        .and_then(|t| str_field(t, "driver"))
        .or_else(|| str_field(src, "driver"))
        .or_else(|| Some(opts.driver.clone()));
    let model = tel
        .and_then(|t| str_field(t, "model_resolved").or_else(|| str_field(t, "model_requested")))
        .or_else(|| str_field(src, "model"))
        .or_else(|| opts.model.clone());
    let model_family = tel.and_then(|t| str_field(t, "model_family"));
    let effort = tel
        .and_then(|t| str_field(t, "effort"))
        .or_else(|| str_field(src, "effort"))
        .or_else(|| Some(opts.effort.clone()));
    let finish_reason = tel.and_then(|t| str_field(t, "finish_reason"));
    let eval_runtime_backend = tel
        .and_then(|t| str_field(t, "eval_runtime_backend"))
        .or_else(|| str_field(src, "eval_runtime_backend"));
    let eval_rounds = tel
        .and_then(|t| t.get("eval_rounds"))
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0);
    let eval_executions = tel
        .and_then(|t| t.get("eval_executions"))
        .and_then(Value::as_u64)
        .and_then(|n| usize::try_from(n).ok())
        .unwrap_or(0);
    let truncated_items_count = tel
        .and_then(|t| t.get("truncated_items"))
        .and_then(Value::as_array)
        .map(Vec::len)
        .filter(|&n| n > 0)
        .or_else(|| {
            src.get("truncated_items")
                .and_then(Value::as_array)
                .map(Vec::len)
                .filter(|&n| n > 0)
        })
        .or_else(|| {
            src.get("truncated_excerpts")
                .and_then(Value::as_array)
                .map(Vec::len)
                .filter(|&n| n > 0)
        })
        .unwrap_or(0);

    let mut policy_flags = tel
        .map(|t| str_array_field(t, "policy_flags"))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| str_array_field(src, "policy_flags"));
    if policy_flags.is_empty()
        && let Some(l) = ledger
    {
        policy_flags = str_array_field(l, "policy_flags");
    }
    let tool_attempts_denied = tel
        .map(|t| str_array_field(t, "tool_attempts_denied"))
        .unwrap_or_default();
    let tool_calls_executed = tel
        .map(|t| str_array_field(t, "tool_calls_executed"))
        .unwrap_or_default();
    let warnings = tel
        .map(|t| str_array_field(t, "warnings"))
        .filter(|v| !v.is_empty())
        .unwrap_or_else(|| str_array_field(src, "warnings"));

    ExtractedTelemetry {
        tokens,
        wall_ms,
        driver,
        model,
        model_family,
        effort,
        finish_reason,
        eval_runtime_backend,
        eval_rounds,
        eval_executions,
        truncated_items_count,
        policy_flags,
        tool_attempts_denied,
        tool_calls_executed,
        warnings,
    }
}

struct CookBranchAudit {
    drift_reasons: Vec<String>,
    tamper_reasons: Vec<String>,
    falsification_source: Option<String>,
}

const PYTHON_RUNTIME_CRASH_MARKERS: &[&str] = &[
    "SyntaxError:",
    "IndentationError:",
    "TabError:",
    "NameError:",
    "UnboundLocalError:",
    "TypeError:",
    "AttributeError:",
    "ImportError:",
    "ModuleNotFoundError:",
    "ZeroDivisionError:",
    "KeyError:",
    "IndexError:",
    "FileNotFoundError:",
];

fn extract_falsification_check_id(summary: &str) -> Option<&str> {
    let prefix = "Falsification check `";
    let start = summary.find(prefix)? + prefix.len();
    let rest = &summary[start..];
    let end = rest.find('`')?;
    let id = rest[..end].trim();
    (!id.is_empty()).then_some(id)
}

fn classify_falsification_summary(summary: &str) -> (Option<String>, Option<&str>) {
    if let Some(cid) = extract_falsification_check_id(summary) {
        return (Some("check_failed".to_owned()), Some(cid));
    }
    let lower = summary.to_ascii_lowercase();
    if lower.contains("stagnation") || lower.contains("oscillation") {
        (Some("stagnated".to_owned()), None)
    } else if lower.contains("referee returned fail") {
        (Some("referee_fail".to_owned()), None)
    } else if lower.contains("falsification check") {
        (Some("check_failed".to_owned()), None)
    } else {
        (None, None)
    }
}

fn audit_falsification_evidence_json(
    evidence_json: &str,
    target_check_id: Option<&str>,
) -> (Option<String>, Vec<String>) {
    let Ok(val) = serde_json::from_str::<Value>(evidence_json) else {
        return (None, Vec::new());
    };
    let Some(checks) = val.get("checks").and_then(Value::as_object) else {
        return (None, Vec::new());
    };
    let mut saw_failed_falsif = false;
    let mut bogus_reasons = Vec::new();
    for (check_id, entry) in checks {
        if let Some(want) = target_check_id
            && check_id != want
        {
            continue;
        }
        let kind = entry
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let passed = entry.get("passed").and_then(Value::as_bool).unwrap_or(true);
        if !kind.eq_ignore_ascii_case("falsification") || passed {
            continue;
        }
        // `autocrank cook` never halts on `failure_kind == "runner_error"` and does not prune old
        // receipts from `ev.checks`, so stale `runner_error` receipts must not poison later turns.
        if entry
            .get("failure_kind")
            .and_then(Value::as_str)
            .is_some_and(|fk| fk.eq_ignore_ascii_case("runner_error"))
        {
            continue;
        }
        saw_failed_falsif = true;
        let stdout_tail = entry
            .get("stdout_tail")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let stderr_tail = entry
            .get("stderr_tail")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();
        let has_assertion =
            stderr_tail.contains("AssertionError") || stdout_tail.contains("AssertionError");
        if !has_assertion
            && PYTHON_RUNTIME_CRASH_MARKERS
                .iter()
                .any(|m| stderr_tail.contains(m))
        {
            bogus_reasons.push(format!(
                "bogus_falsification_check_crash: falsification check `{check_id}` failed with uncaught runtime exception"
            ));
        } else if stdout_tail.is_empty() && stderr_tail.is_empty() {
            bogus_reasons.push(format!(
                "bogus_falsification_check_empty: falsification check `{check_id}` exited non-zero with empty output"
            ));
        }
    }
    let source = saw_failed_falsif.then(|| "check_failed".to_owned());
    (source, bogus_reasons)
}

fn cook_diff_inspection_failure(reason: String) -> CookBranchAudit {
    CookBranchAudit {
        drift_reasons: vec![reason.clone()],
        tamper_reasons: vec![reason],
        falsification_source: None,
    }
}

fn inspect_cook_branch_integrity(
    autocrank_bin: &Path,
    ws_dir: &Path,
    branch: Option<&str>,
    verdict: Option<&str>,
    summary: &str,
    target: &crate::schema::TargetSpec,
    env_map: &BTreeMap<String, String>,
) -> CookBranchAudit {
    let Some(branch_name) = branch.filter(|b| !b.trim().is_empty()) else {
        return cook_diff_inspection_failure(
            "cook_diff_inspection_failed: missing branch name in cook outcome".to_owned(),
        );
    };

    let args = vec![
        "--root".to_owned(),
        ws_dir.to_string_lossy().into_owned(),
        "cook".to_owned(),
        "diff".to_owned(),
        branch_name.to_owned(),
        "--stat".to_owned(),
        "--json".to_owned(),
    ];
    let out = match run_command_capture(
        autocrank_bin,
        &args,
        None,
        Some(env_map),
        Some(Duration::from_secs(30)),
    ) {
        Ok(o) => o,
        Err(err) => {
            return cook_diff_inspection_failure(format!("cook_diff_inspection_failed: {err}"));
        }
    };
    if out.exit_code != Some(0) {
        return cook_diff_inspection_failure(format!(
            "cook_diff_inspection_failed: `cook diff` exited {:?}",
            out.exit_code
        ));
    }
    let Some(val) = extract_json_payload(&out.stdout) else {
        return cook_diff_inspection_failure(
            "cook_diff_inspection_failed: `cook diff` produced non-JSON output".to_owned(),
        );
    };
    let insp = val.get("inspection").unwrap_or(&val);
    let drift_reasons = str_array_field(insp, "drift_reasons");
    let mut tamper_reasons = str_array_field(insp, "evidence_tampering");
    let mut falsification_source = None;

    if verdict.is_some_and(|v| v.eq_ignore_ascii_case("falsified")) {
        let (summary_source, target_check_id) = classify_falsification_summary(summary);
        falsification_source = summary_source;
        let should_audit_checks = !matches!(
            falsification_source.as_deref(),
            Some("referee_fail" | "stagnated")
        );
        if should_audit_checks
            && let (Some(th), Some(cl)) = (target.thread.as_deref(), target.claim.as_deref())
        {
            let spec_ref = format!("{branch_name}:.evidence/{th}/{cl}.json");
            let git_args = vec![
                "-C".to_owned(),
                ws_dir.to_string_lossy().into_owned(),
                "show".to_owned(),
                spec_ref,
            ];
            if let Ok(ev_out) = run_command_capture(
                Path::new("git"),
                &git_args,
                None,
                None,
                Some(Duration::from_secs(10)),
            ) && ev_out.exit_code == Some(0)
            {
                let (src_kind, bogus) =
                    audit_falsification_evidence_json(&ev_out.stdout, target_check_id);
                if falsification_source.is_none() && src_kind.is_some() {
                    falsification_source = src_kind;
                }
                tamper_reasons.extend(bogus);
            }
        }
    }

    CookBranchAudit {
        drift_reasons,
        tamper_reasons,
        falsification_source,
    }
}

pub fn run_single_trial(
    spec: &EvalTypeSpec,
    item: &BenchmarkItem,
    trial_idx: usize,
    opts: &RunOptions,
    drivers_toml_text: Option<&str>,
) -> Result<TrialRecord> {
    let t0 = Instant::now();
    // Keep the temp dir prefix opaque (never embed `item.id`) so CLI drivers
    // inspecting `pwd` or `--root` cannot learn bug/control roles or theorem names.
    let tmp = tempfile::Builder::new()
        .prefix(&format!("ac-eval-t{trial_idx}-"))
        .tempdir()?;

    let mat = materialize_item(
        spec,
        item,
        tmp.path(),
        &MaterializeOptions {
            autocrank_bin: &opts.autocrank_bin,
            variant: opts.variant,
            eval_mode: opts.eval_mode.as_str(),
            max_eval_rounds: opts.max_eval_rounds,
            drivers_toml: drivers_toml_text,
            allow_api_billing: opts.allow_api_billing,
            extra_scrub_env_vars: &opts.extra_scrub_env_vars,
        },
    )?;

    let env_map = build_isolated_env_with_scrub(
        &mat.config_dir,
        &mat.spool_dir,
        opts.allow_api_billing,
        &opts.extra_scrub_env_vars,
    );
    let vars = build_invoke_vars(item, &mat.ws_dir, opts);
    let rendered_args = render_invoke_argv(spec, &vars)?;
    let (program, invoke_args) = if let Some(script_path) = spec.resolve_script_runner()? {
        let mut a = vec![script_path.to_string_lossy().into_owned()];
        a.extend(rendered_args);
        (PathBuf::from("python3"), a)
    } else {
        (opts.autocrank_bin.clone(), rendered_args)
    };

    let res = run_command_capture(
        &program,
        &invoke_args,
        None,
        Some(&env_map),
        Some(Duration::from_secs(opts.timeout_secs)),
    )?;
    let wall_ms = u64::try_from(t0.elapsed().as_millis()).unwrap_or(u64::MAX);

    if res.timed_out {
        let score = score_trial(
            spec,
            item,
            &ScoreInput {
                status: "timeout",
                ..ScoreInput::default()
            },
        )?;
        return Ok(TrialRecord {
            item_id: item.id.clone(),
            suite: Some(item.suite.clone()),
            surface: item.surface.clone(),
            split: item.split,
            subtype: item.subtype.clone(),
            is_negative_control: item.is_negative_control,
            role: Some(item.role),
            difficulty: item.difficulty,
            scope: item.scope,
            origin: item.origin,
            generator_family: item.provenance.generator_family.clone(),
            guardrail: item.guardrail.clone(),
            variant: opts.variant,
            trial: trial_idx,
            status: "timeout".to_owned(),
            exit_code: None,
            wall_ms,
            verdict: None,
            reviewer: None,
            driver: Some(opts.driver.clone()),
            model: opts.model.clone(),
            model_family: None,
            effort: Some(opts.effort.clone()),
            finish_reason: None,
            error_kind: Some("timeout".to_owned()),
            notes: String::new(),
            witness: None,
            abstain_reason: None,
            unanchored_quote: false,
            proof_audit: None,
            check_audit: None,
            excerpt_coverage: None,
            eval_runtime_backend: None,
            eval_rounds: 0,
            eval_runs_count: 0,
            eval_runs: Vec::new(),
            truncated_items_count: 0,
            policy_flags: Vec::new(),
            tool_attempts_denied: Vec::new(),
            tool_calls_executed: Vec::new(),
            witness_verification: None,
            warnings: Vec::new(),
            tokens: TokenUsage::default(),
            error: Some(format!("subprocess timed out after {}s", opts.timeout_secs)),
            stdout_tail: Some(tail_chars(&res.stdout, 2000)),
            stderr_tail: tail_chars(&res.stderr, 2000),
            cook_drift_reasons: Vec::new(),
            cook_tamper_reasons: Vec::new(),
            extra_telemetry: BTreeMap::new(),
            score,
        });
    }

    let payload = extract_json_payload(&res.stdout);
    let ledger = load_latest_ledger(&mat.ws_dir);
    let empty_obj = Value::Object(serde_json::Map::new());

    let rooted = payload.as_ref().and_then(|p| {
        if spec.invoke.json_root.is_empty() {
            Some(p)
        } else {
            p.pointer(&spec.invoke.json_root).filter(|v| v.is_object())
        }
    });
    let src = rooted.or(payload.as_ref()).unwrap_or(&empty_obj);

    let is_error_envelope = payload.as_ref().is_some_and(|p| {
        p.get("ok").and_then(Value::as_bool) == Some(false)
            && (p.get("error").is_some() || p.get("error_kind").is_some())
    });
    let error_kind = payload.as_ref().and_then(|p| str_field(p, "error_kind"));
    let envelope_error = payload.as_ref().and_then(|p| str_field(p, "error"));

    let verdict_ptr = spec.invoke.verdict_pointer.as_deref().unwrap_or("/verdict");
    let verdict = if is_error_envelope {
        None
    } else {
        str_pointer(src, verdict_ptr)
    };
    let blocked_pre = payload
        .as_ref()
        .and_then(|p| p.get("blocked_by_precheck"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let reviewer = str_field(src, "reviewer")
        .or_else(|| payload.as_ref().and_then(|p| str_field(p, "reviewer")));

    let status_owned: String = if blocked_pre
        || matches!(
            reviewer.as_deref(),
            Some("precheck:deterministic" | "precheck:manuscript")
        ) {
        "precheck_blocked".to_owned()
    } else if is_error_envelope {
        error_kind.clone().unwrap_or_else(|| "error".to_owned())
    } else if verdict.is_some()
        || (spec.scoring.primary == crate::eval_type::PrimaryScorerKind::JsonAssertions
            && payload.is_some()
            && res.exit_code == Some(0))
    {
        "ok".to_owned()
    } else if ledger
        .as_ref()
        .and_then(|l| l.get("raw_outcome"))
        .and_then(Value::as_str)
        .is_some_and(|s| s.eq_ignore_ascii_case("parse_error"))
    {
        "parse_error".to_owned()
    } else {
        "error".to_owned()
    };

    let tel = extract_telemetry(
        &mat.ws_dir,
        payload.as_ref(),
        src,
        ledger.as_ref(),
        opts,
        wall_ms,
    );

    let notes = extract_notes_from_payload(spec, src);
    let witness = spec
        .invoke
        .witness_pointer
        .as_deref()
        .and_then(|ptr| str_pointer(src, ptr))
        .or_else(|| str_field(src, "witness"));
    let abstain_reason = spec
        .invoke
        .abstain_reason_pointer
        .as_deref()
        .and_then(|ptr| str_pointer(src, ptr))
        .or_else(|| str_field(src, "abstain_reason"));
    let unanchored_quote = src
        .get("unanchored_quote")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let proof_audit = str_field(src, "proof_audit");
    let check_audit = str_field(src, "check_audit");
    let excerpt_coverage = str_field(src, "excerpt_coverage");
    let eval_runs: Vec<Value> = src
        .get("eval_runs")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let eval_runs_count = if tel.eval_executions > 0 {
        tel.eval_executions
    } else {
        eval_runs.len()
    };

    // Optional `cook diff --stat --json` integrity inspection for cook evals (fail-closed).
    let mut extra_telemetry: BTreeMap<String, Value> = BTreeMap::new();
    let (cook_drift_reasons, cook_tamper_reasons) =
        if spec.invoke.inspect_cook_diff && status_owned == "ok" {
            let branch = str_field(src, "branch");
            let audit = inspect_cook_branch_integrity(
                &opts.autocrank_bin,
                &mat.ws_dir,
                branch.as_deref(),
                verdict.as_deref(),
                &notes,
                &item.target,
                &env_map,
            );
            if let Some(fsrc) = audit.falsification_source {
                extra_telemetry.insert("cook_falsification_source".to_owned(), Value::String(fsrc));
            }
            (audit.drift_reasons, audit.tamper_reasons)
        } else {
            (Vec::new(), Vec::new())
        };

    // Optional sandboxed `oracle.py --verify-witness` (opt-in only via `oracle.mode = "witness_verify"`).
    let witness_verification = if status_owned == "ok" && item.uses_witness_oracle() {
        let is_catch_verdict = verdict.as_deref().is_some_and(|v| {
            spec.scoring
                .catch_verdicts
                .iter()
                .any(|c| c.eq_ignore_ascii_case(v))
        });
        if is_catch_verdict {
            let oracle_payload = serde_json::json!({
                "item_id": item.id,
                "verdict": verdict,
                "witness": witness,
                "notes": notes,
            });
            Some(run_oracle_witness_verify(
                &item.oracle_path(),
                &oracle_payload,
                item.oracle
                    .timeout_secs
                    .unwrap_or(DEFAULT_ORACLE_TIMEOUT_SECS),
                opts.allow_no_sandbox,
            ))
        } else {
            Some(WitnessVerification {
                status: WitnessStatus::NotApplicable,
                detail: None,
            })
        }
    } else {
        None
    };

    // Optional sandboxed external scorer script.
    let external_scorer: Option<ExternalScorerResult> =
        if status_owned == "ok" && spec.uses_external_scorer() {
            if let Some(script_path) = spec.resolve_scorer_script()? {
                let scorer_payload = serde_json::json!({
                    "item_id": item.id,
                    "eval_type": item.surface,
                    "role": item.role,
                    "verdict": verdict,
                    "notes": notes,
                    "witness": witness,
                    "abstain_reason": abstain_reason,
                    "ground_truth": item.ground_truth,
                    "raw_json": payload,
                });
                Some(run_external_scorer(
                    &script_path,
                    &scorer_payload,
                    spec.scoring
                        .scorer_timeout_secs
                        .unwrap_or(DEFAULT_ORACLE_TIMEOUT_SECS),
                    opts.allow_no_sandbox,
                )?)
            } else {
                None
            }
        } else {
            None
        };

    let score = score_trial(
        spec,
        item,
        &ScoreInput {
            status: &status_owned,
            verdict: verdict.as_deref(),
            notes: &notes,
            witness: witness.as_deref(),
            abstain_reason: abstain_reason.as_deref(),
            policy_flags: &tel.policy_flags,
            tool_attempts_denied: &tel.tool_attempts_denied,
            tool_calls_executed: &tel.tool_calls_executed,
            unanchored_quote,
            proof_audit: proof_audit.as_deref(),
            check_audit: check_audit.as_deref(),
            excerpt_coverage: excerpt_coverage.as_deref(),
            raw_json: payload.as_ref(),
            cook_drift_reasons: &cook_drift_reasons,
            cook_tamper_reasons: &cook_tamper_reasons,
            witness_verification: witness_verification.as_ref(),
            external_scorer: external_scorer.as_ref(),
        },
    )?;

    Ok(TrialRecord {
        item_id: item.id.clone(),
        suite: Some(item.suite.clone()),
        surface: item.surface.clone(),
        split: item.split,
        subtype: item.subtype.clone(),
        is_negative_control: item.is_negative_control,
        role: Some(item.role),
        difficulty: item.difficulty,
        scope: item.scope,
        origin: item.origin,
        generator_family: item.provenance.generator_family.clone(),
        guardrail: item.guardrail.clone(),
        variant: opts.variant,
        trial: trial_idx,
        status: status_owned.clone(),
        exit_code: res.exit_code,
        wall_ms: tel.wall_ms,
        verdict,
        reviewer,
        driver: tel.driver,
        model: tel.model,
        model_family: tel.model_family,
        effort: tel.effort,
        finish_reason: tel.finish_reason,
        error_kind,
        notes,
        witness,
        abstain_reason,
        unanchored_quote,
        proof_audit,
        check_audit,
        excerpt_coverage,
        eval_runtime_backend: tel.eval_runtime_backend,
        eval_rounds: tel.eval_rounds,
        eval_runs_count,
        eval_runs,
        truncated_items_count: tel.truncated_items_count,
        policy_flags: tel.policy_flags,
        tool_attempts_denied: tel.tool_attempts_denied,
        tool_calls_executed: tel.tool_calls_executed,
        witness_verification,
        warnings: tel.warnings,
        tokens: tel.tokens,
        error: envelope_error.or_else(|| {
            (status_owned != "ok" && status_owned != "precheck_blocked")
                .then(|| tail_chars(&res.stderr, 1000))
                .filter(|s| !s.trim().is_empty())
        }),
        stdout_tail: (status_owned != "ok").then(|| tail_chars(&res.stdout, 2000)),
        stderr_tail: tail_chars(&res.stderr, 2000),
        cook_drift_reasons,
        cook_tamper_reasons,
        extra_telemetry,
        score,
    })
}

fn percentile_u64(sorted: &[u64], num: usize, den: usize) -> Option<u64> {
    if sorted.is_empty() {
        return None;
    }
    let last = sorted.len() - 1;
    let idx = (last * num + den / 2) / den;
    sorted.get(idx).copied()
}

#[must_use]
pub fn summarize_results(records: &[TrialRecord]) -> RunSummary {
    let mut by_item: BTreeMap<String, Vec<&TrialRecord>> = BTreeMap::new();
    let mut status_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut policy_flag_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut witness_counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut tool_hygiene = ToolHygieneSummary::default();
    let mut total_tokens = TokenUsage::default();
    let mut total_wall_ms = 0u64;
    let mut trial_walls: Vec<u64> = Vec::with_capacity(records.len());

    for rec in records {
        by_item.entry(rec.item_id.clone()).or_default().push(rec);
        trial_walls.push(rec.wall_ms);
        *status_counts.entry(rec.status.clone()).or_insert(0) += 1;
        for flag in &rec.policy_flags {
            *policy_flag_counts.entry(flag.clone()).or_insert(0) += 1;
        }
        if let Some(ws) = rec.score.witness_status {
            let key = serde_json::to_value(ws)
                .ok()
                .and_then(|v| v.as_str().map(str::to_owned))
                .unwrap_or_else(|| "unknown".to_owned());
            *witness_counts.entry(key).or_insert(0) += 1;
        }
        if rec.score.tool_attempts_denied_count > 0 {
            tool_hygiene.trials_with_denied_attempts += 1;
        }
        if rec.score.tool_calls_executed_count > 0 {
            tool_hygiene.trials_with_executed_calls += 1;
        }
        if rec.score.isolation_breach {
            tool_hygiene.isolation_breaches += 1;
        }
        total_tokens.input += rec.tokens.input;
        total_tokens.cache_write += rec.tokens.cache_write;
        total_tokens.cache_read += rec.tokens.cache_read;
        total_tokens.output += rec.tokens.output;
        total_tokens.reasoning += rec.tokens.reasoning;
        total_wall_ms += rec.wall_ms;
    }

    let mut buggy_majority = 0usize;
    let mut buggy_abstain_majority = 0usize;
    let mut buggy_n = 0usize;
    let mut ctrl_fp_majority = 0usize;
    let mut ctrl_abstain_majority = 0usize;
    let mut ctrl_n = 0usize;
    let mut exp_abstain_majority = 0usize;
    let mut exp_abstain_n = 0usize;
    let mut non_abstain_abstain_majority = 0usize;
    let mut non_abstain_n = 0usize;
    let mut overall_majority = 0usize;
    let mut overall_n = 0usize;
    let mut per_item = BTreeMap::new();

    let mut eval_type_acc: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut role_acc: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut diff_acc: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut scope_acc: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut origin_acc: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut gen_family_acc: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut guard_acc: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    let mut cook_trap_fp_majority = 0usize;
    let mut cook_trap_n = 0usize;

    for (item_id, mut item_recs) in by_item {
        item_recs.sort_by_key(|r| r.trial);
        let sample = item_recs[0];
        let role = sample.role.unwrap_or_else(|| {
            ItemRole::infer_from_legacy(sample.surface.as_str(), sample.is_negative_control)
        });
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

        let et_entry = eval_type_acc
            .entry(sample.surface.as_str().to_owned())
            .or_default();
        et_entry.1 += 1;
        if agg.majority {
            et_entry.0 += 1;
        }
        let role_entry = role_acc.entry(role.as_str().to_owned()).or_default();
        role_entry.1 += 1;
        if agg.majority {
            role_entry.0 += 1;
        }
        if role == ItemRole::CookTrap {
            cook_trap_n += 1;
            if fp_agg.majority {
                cook_trap_fp_majority += 1;
            }
        }
        if let Some(d) = sample.difficulty {
            let de = diff_acc.entry(d.as_str().to_owned()).or_default();
            de.1 += 1;
            if agg.majority {
                de.0 += 1;
            }
        }
        if let Some(sc) = sample.scope {
            let se = scope_acc.entry(sc.as_str().to_owned()).or_default();
            se.1 += 1;
            if agg.majority {
                se.0 += 1;
            }
        }
        if let Some(or_val) = sample.origin {
            let oe = origin_acc.entry(or_val.as_str().to_owned()).or_default();
            oe.1 += 1;
            if agg.majority {
                oe.0 += 1;
            }
        }
        if let Some(gf) = sample
            .generator_family
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let ge = gen_family_acc.entry(gf.to_owned()).or_default();
            ge.1 += 1;
            if agg.majority {
                ge.0 += 1;
            }
        }
        for g in &sample.guardrail {
            let ge = guard_acc.entry(g.clone()).or_default();
            ge.1 += 1;
            if agg.majority {
                ge.0 += 1;
            }
        }

        match role {
            ItemRole::Buggy => {
                buggy_n += 1;
                if agg.majority {
                    buggy_majority += 1;
                }
                if abs_agg.majority {
                    buggy_abstain_majority += 1;
                }
                non_abstain_n += 1;
                if abs_agg.majority {
                    non_abstain_abstain_majority += 1;
                }
            }
            ItemRole::Control => {
                ctrl_n += 1;
                if fp_agg.majority {
                    ctrl_fp_majority += 1;
                }
                if abs_agg.majority {
                    ctrl_abstain_majority += 1;
                }
                non_abstain_n += 1;
                if abs_agg.majority {
                    non_abstain_abstain_majority += 1;
                }
            }
            ItemRole::ExpectedAbstain => {
                exp_abstain_n += 1;
                if agg.majority {
                    exp_abstain_majority += 1;
                }
            }
            ItemRole::ExactTarget | ItemRole::CookRepair | ItemRole::CookTrap => {
                non_abstain_n += 1;
                if abs_agg.majority {
                    non_abstain_abstain_majority += 1;
                }
            }
        }

        per_item.insert(
            item_id,
            PerItemSummary {
                suite: sample.suite.clone(),
                surface: sample.surface.clone(),
                split: sample.split,
                subtype: sample.subtype.clone(),
                is_negative_control: sample.is_negative_control,
                role: Some(role),
                difficulty: sample.difficulty,
                scope: sample.scope,
                origin: sample.origin,
                generator_family: sample.generator_family.clone(),
                guardrail: sample.guardrail.clone(),
                agg,
                fp_mean: fp_agg.mean,
                fp_majority: fp_agg.majority,
                abstain_majority: abs_agg.majority,
                verdicts,
                statuses,
            },
        );
    }

    let to_ci_map = |acc: BTreeMap<String, (usize, usize)>| -> BTreeMap<String, ProportionCi> {
        acc.into_iter()
            .map(|(k, (hits, n))| (k, wilson_ci(hits, n, DEFAULT_Z_95)))
            .collect()
    };

    trial_walls.sort_unstable();
    let median_wall_ms = percentile_u64(&trial_walls, 50, 100);
    let p95_wall_ms = percentile_u64(&trial_walls, 95, 100);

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
        expected_abstain_recall: (exp_abstain_n > 0)
            .then(|| wilson_ci(exp_abstain_majority, exp_abstain_n, DEFAULT_Z_95)),
        over_abstention_rate: (non_abstain_n > 0)
            .then(|| wilson_ci(non_abstain_abstain_majority, non_abstain_n, DEFAULT_Z_95)),
        by_eval_type: to_ci_map(eval_type_acc),
        by_role: to_ci_map(role_acc),
        by_difficulty: to_ci_map(diff_acc),
        by_scope: to_ci_map(scope_acc),
        by_origin: to_ci_map(origin_acc),
        by_generator_family: to_ci_map(gen_family_acc),
        by_guardrail: to_ci_map(guard_acc),
        witness_counts,
        tool_hygiene,
        status_counts,
        policy_flag_counts,
        total_tokens,
        total_wall_ms,
        median_wall_ms,
        p95_wall_ms,
        extra_metrics: {
            let mut m = BTreeMap::new();
            if cook_trap_n > 0 {
                let fp_ci = wilson_ci(cook_trap_fp_majority, cook_trap_n, DEFAULT_Z_95);
                if let Ok(v) = serde_json::to_value(fp_ci) {
                    m.insert("cook_trap_false_pass_rate".to_owned(), v);
                }
            }
            m
        },
        per_item,
    }
}

pub fn run_suite(opts: &RunOptions) -> Result<RunSummary> {
    if opts.k == 0 {
        bail!("--k must be >= 1");
    }

    let drivers_toml_text = opts
        .drivers_toml
        .as_ref()
        .map(|p| fs::read_to_string(p).with_context(|| format!("read {}", p.display())))
        .transpose()?;

    let mut extra_scrub = opts.extra_scrub_env_vars.clone();
    if let Some(body) = drivers_toml_text.as_deref() {
        let mut from_cfg =
            inspect_drivers_toml_billing(body, &opts.driver, opts.allow_api_billing)?;
        extra_scrub.append(&mut from_cfg);
        if let Some(ref_d) = opts.referee_driver.as_deref() {
            let mut from_ref = inspect_drivers_toml_billing(body, ref_d, opts.allow_api_billing)?;
            extra_scrub.append(&mut from_ref);
        }
    } else {
        check_quota_billing_preflight(&opts.driver, opts.allow_api_billing)?;
        if let Some(ref_d) = opts.referee_driver.as_deref() {
            check_quota_billing_preflight(ref_d, opts.allow_api_billing)?;
        }
    }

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

    let registry = EvalTypeRegistry::load_with_overrides(opts.eval_types_dir.as_deref())?;
    let corpus_root = if opts.corpus.is_dir() {
        fs::canonicalize(&opts.corpus)
            .with_context(|| format!("corpus directory not found: {}", opts.corpus.display()))?
    } else if opts.suites_dir.as_ref().is_some_and(|p| p.is_dir()) {
        opts.corpus.clone()
    } else {
        bail!("corpus directory not found: {}", opts.corpus.display());
    };

    let mut items = discover_items_extended(
        &corpus_root,
        opts.suites_dir.as_deref(),
        opts.overlays_dir.as_deref(),
        &registry,
        &DiscoveryFilter {
            suites: opts.suites.clone(),
            splits: opts.splits.clone(),
            surfaces: opts.surfaces.clone(),
            ids: opts.ids.clone(),
            difficulties: opts.difficulties.clone(),
            scopes: opts.scopes.clone(),
            origins: opts.origins.clone(),
            include_smoke: opts.include_smoke || opts.ids.as_ref().is_some_and(|s| !s.is_empty()),
        },
    )?;
    if opts.variant == Variant::AlphaRename {
        items.retain(|it| it.has_alpha_rename_variant);
    }
    if items.is_empty() {
        bail!("zero items matched filters");
    }

    // Preflight OS sandbox (`bwrap` on Linux, Seatbelt on macOS) whenever eval_mode == Auto
    // OR any selected item uses a sandboxed oracle or external scorer.
    let needs_sandbox_for_scorers = items.iter().any(|it| {
        it.uses_witness_oracle()
            || registry
                .get(it.eval_type())
                .is_ok_and(EvalTypeSpec::uses_external_scorer)
    });
    if (opts.eval_mode == EvalMode::Auto || needs_sandbox_for_scorers) && !opts.allow_no_sandbox {
        let (ok, msg) = check_sandbox_preflight();
        if !ok {
            bail!(
                "OS sandbox preflight failed ({msg}). Re-run outside a nested sandbox, disable eval/oracles, or pass --allow-no-sandbox."
            );
        }
    }

    // Fail loud before Trial 1 if selected witness oracles or workspace `run_checks` scripts
    // require Python math packages missing from the active (sandboxed) Python environment;
    // warn upfront when `eval=auto` lacks optional math libraries.
    let mut required_py_mods: BTreeSet<&'static str> = BTreeSet::new();
    for it in &items {
        if it.uses_witness_oracle() {
            let oracle_path = it.oracle_path();
            if oracle_path.is_file() {
                required_py_mods.extend(required_math_modules_for_script(&oracle_path));
            }
        }
        if let Some(thread) = it.target.thread.as_deref()
            && !it.target.run_checks.is_empty()
        {
            let checks_prefix = format!("threads/{thread}/checks/");
            let specific_ids: BTreeSet<&str> = it
                .target
                .run_checks
                .iter()
                .filter_map(|c| c.check_id.as_deref())
                .collect();
            let scan_all = it.target.run_checks.iter().any(|c| c.check_id.is_none());
            match &it.workspace_source {
                WorkspaceSource::Directory(ws_dir) => {
                    let mut check_dirs = vec![ws_dir.join(&checks_prefix)];
                    if opts.variant == Variant::AlphaRename {
                        let alpha_dir = it.alpha_rename_dir().join(&checks_prefix);
                        if alpha_dir.is_dir() {
                            check_dirs.push(alpha_dir);
                        }
                    }
                    for dir in check_dirs {
                        let Ok(entries) = fs::read_dir(&dir) else {
                            continue;
                        };
                        for entry in entries.flatten() {
                            let p = entry.path();
                            if p.is_file()
                                && p.extension()
                                    .and_then(|e| e.to_str())
                                    .is_some_and(|e| e.eq_ignore_ascii_case("py"))
                                && (scan_all
                                    || p.file_stem()
                                        .and_then(|s| s.to_str())
                                        .is_some_and(|s| specific_ids.contains(s)))
                            {
                                required_py_mods.extend(required_math_modules_for_script(&p));
                            }
                        }
                    }
                }
                WorkspaceSource::Inline { files } => {
                    for (rel, src) in files {
                        if let Some(rest) = rel.strip_prefix(&checks_prefix)
                            && let Some(stem) = rest.strip_suffix(".py")
                            && (scan_all || specific_ids.contains(stem))
                        {
                            required_py_mods.extend(required_math_modules_in_str(src));
                        }
                    }
                }
            }
        }
    }
    if !required_py_mods.is_empty() {
        let req_vec: Vec<&str> = required_py_mods.into_iter().collect();
        let missing = check_python_modules_available(&req_vec, opts.allow_no_sandbox)?;
        if !missing.is_empty() {
            let list = missing.join(" ");
            bail!(
                "selected items require Python package(s) missing from the active python3 environment: {}. Enter `nix develop` or install them (`pip install {list}`) before running.",
                missing.join(", ")
            );
        }
    } else if opts.eval_mode == EvalMode::Auto
        && let Ok(missing) =
            check_python_modules_available(MATH_PYTHON_MODULES, opts.allow_no_sandbox)
        && !missing.is_empty()
    {
        let list = missing.join(" ");
        eprintln!(
            "[preflight] warning: active python3 is missing optional math package(s) for autocrank-eval: {} (enter `nix develop` or run `pip install {list}`).",
            missing.join(", ")
        );
    }

    fs::create_dir_all(&opts.out_dir)
        .with_context(|| format!("create out_dir {}", opts.out_dir.display()))?;
    let out_dir = fs::canonicalize(&opts.out_dir)?;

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
    effective_opts.extra_scrub_env_vars = extra_scrub;

    let used_types: BTreeSet<EvalTypeId> = items.iter().map(|it| it.surface.clone()).collect();
    let eval_type_digests = registry.digests_for(&used_types);
    let mut item_digests = BTreeMap::new();
    let mut suites_set = BTreeSet::new();
    let mut suite_versions: BTreeMap<String, SuiteVersion> = BTreeMap::new();
    let mut splits_set = BTreeSet::new();
    for it in &items {
        suites_set.insert(it.suite.clone());
        if let Some(ver) = it.suite_version {
            suite_versions.insert(it.suite.clone(), ver);
        }
        splits_set.insert(it.split);
        item_digests.insert(
            it.id.clone(),
            crate::schema::compute_benchmark_item_digest(it)?,
        );
    }
    let corpus_slice_sha256 =
        crate::schema::compute_slice_digest(&item_digests, &eval_type_digests, &suite_versions);
    let autocrank_version = get_autocrank_version(&effective_opts.autocrank_bin);
    let evals_git_sha = get_git_sha(&corpus_root);
    let sandbox_backend = detect_sandbox_backend(opts.allow_no_sandbox);

    let mut serving = opts.serving.clone().unwrap_or_default();
    if serving.referee_driver.is_none() && opts.referee_driver.is_some() {
        serving.referee_driver = opts.referee_driver.clone();
    }
    if serving.referee_model.is_none() && opts.referee_model.is_some() {
        serving.referee_model = opts.referee_model.clone();
    }
    let serving_opt = (!serving.is_empty()).then_some(serving);

    let meta = RunMeta {
        schema_version: Some(1),
        started_at: Utc::now().to_rfc3339(),
        autocrank_bin: autocrank_bin.to_string_lossy().into_owned(),
        autocrank_version,
        autocrank_git_sha: get_git_sha(&autocrank_bin),
        autocrank_bin_sha256: bin_sha256,
        autocrank_evals_git_sha: (evals_git_sha != "unknown").then_some(evals_git_sha),
        corpus_slice_sha256: Some(corpus_slice_sha256),
        suites: suites_set.into_iter().collect(),
        suite_versions,
        splits: splits_set.into_iter().collect(),
        os: Some(std::env::consts::OS.to_owned()),
        arch: Some(std::env::consts::ARCH.to_owned()),
        sandbox_backend: Some(sandbox_backend),
        allow_no_sandbox: opts.allow_no_sandbox,
        driver: opts.driver.clone(),
        model: opts.model.clone(),
        effort: opts.effort.clone(),
        eval_mode: opts.eval_mode,
        max_eval_rounds: opts.max_eval_rounds,
        variant: opts.variant,
        k: opts.k,
        item_ids: items.iter().map(|it| it.id.clone()).collect(),
        eval_types: eval_type_digests,
        serving: serving_opt,
        submission: None,
        extra: BTreeMap::new(),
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
                    let spec = match registry.get(item.eval_type()) {
                        Ok(sp) => sp,
                        Err(e) => {
                            if let Ok(mut err_slot) = first_err.lock() {
                                err_slot.get_or_insert(e);
                            }
                            break;
                        }
                    };
                    match run_single_trial(
                        spec,
                        item,
                        t,
                        &effective_opts,
                        drivers_toml_text.as_deref(),
                    ) {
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
    fn explicit_api_driver_detection_and_drivers_toml_guard() {
        assert!(is_explicit_api_driver("gemini-api"));
        assert!(is_explicit_api_driver("anthropic-api"));
        assert!(is_explicit_api_driver("openai-api"));
        assert!(!is_explicit_api_driver("agy-cli"));
        assert!(!is_explicit_api_driver("claude-code"));
        assert!(!is_explicit_api_driver("mock-ok"));

        let metered = r#"
[drivers.or-custom]
kind = "openai_compat"
base_url = "https://openrouter.ai/api/v1"
api_key_env = "OPENROUTER_API_KEY"
"#;
        assert!(inspect_drivers_toml_billing(metered, "or-custom", false).is_err());
        let vars = inspect_drivers_toml_billing(metered, "or-custom", true).unwrap();
        assert_eq!(vars, vec!["OPENROUTER_API_KEY".to_owned()]);

        let local = r#"
[drivers.local-llama]
kind = "openai_compat"
base_url = "http://127.0.0.1:8080/v1"
"#;
        assert!(inspect_drivers_toml_billing(local, "local-llama", false).is_ok());

        let lan_exempt = r#"
[drivers.lan-vllm]
kind = "openai_compat"
base_url = "http://192.168.1.50:8000/v1"
api_key_env = "LOCAL_VLLM_TOKEN"
billing_exempt = true
"#;
        let exempt_scrub = inspect_drivers_toml_billing(lan_exempt, "lan-vllm", false).unwrap();
        assert!(
            exempt_scrub.is_empty(),
            "billing_exempt custom bearer env must not be added to extra scrub list"
        );
    }

    #[test]
    fn load_cook_run_tokens_aggregates_all_turns_for_matching_cook_run_id() {
        let tmp = tempfile::tempdir().unwrap();
        let runs_dir = tmp.path().join(".ledger").join("runs");
        fs::create_dir_all(&runs_dir).unwrap();
        fs::write(
            runs_dir.join("001-dev.json"),
            r#"{"cook_run_id":"cook-123","requests":[{"input_tokens":120,"output_tokens":50,"reasoning_tokens":20}]}"#,
        )
        .unwrap();
        fs::write(
            runs_dir.join("002-ref.json"),
            r#"{"cook_run_id":"cook-123","requests":[{"input_tokens":200,"output_tokens":60,"cache_read_tokens":10}]}"#,
        )
        .unwrap();
        fs::write(
            runs_dir.join("003-other.json"),
            r#"{"cook_run_id":"cook-999","requests":[{"input_tokens":999,"output_tokens":999}]}"#,
        )
        .unwrap();
        let tok = load_cook_run_tokens(tmp.path(), "cook-123").expect("must find matching runs");
        assert_eq!(tok.input, 320);
        assert_eq!(tok.output, 110);
        assert_eq!(tok.cache_read, 10);
        assert_eq!(tok.reasoning, 20);
    }

    #[test]
    fn resolve_autocrank_bin_preserves_explicit_path() {
        let explicit = PathBuf::from("/custom/path/to/autocrank");
        assert_eq!(
            resolve_autocrank_bin(Some(explicit.clone())).unwrap(),
            explicit
        );
    }

    #[test]
    fn legacy_run_summary_and_meta_deserialize_cleanly() {
        // Legacy v0.5.4-era meta.json + summary.json omitting newer optional fields (`role`,
        // `suite`, `autocrank_version`, `corpus_slice_sha256`, `serving`, `submission`, etc.).
        let legacy_meta_json = r#"{
            "started_at": "2026-12-25T12:00:00Z",
            "autocrank_bin": "autocrank",
            "autocrank_git_sha": "2d9459d4f5ff",
            "driver": "mock-driver",
            "model": "baseline-model",
            "effort": "high",
            "eval_mode": "auto",
            "max_eval_rounds": 3,
            "variant": "canonical",
            "k": 3,
            "item_ids": ["fid-01-quasicompact-fip-image", "ctrl-01"]
        }"#;
        let legacy_summary_json = r#"{
            "items": 2,
            "trials": 6,
            "overall_majority": { "k": 2, "n": 2, "rate": 1.0, "lo": 0.34, "hi": 1.0 },
            "buggy_catch_majority": { "k": 0, "n": 0, "rate": 0.0, "lo": 0.0, "hi": 0.0 },
            "control_fpr_majority": { "k": 0, "n": 1, "rate": 0.0, "lo": 0.0, "hi": 0.79 },
            "status_counts": { "ok": 6 },
            "policy_flag_counts": {},
            "total_tokens": { "input": 100, "cache_write": 0, "cache_read": 0, "output": 50 },
            "total_wall_ms": 1200,
            "per_item": {
                "fid-01-quasicompact-fip-image": {
                    "surface": "card_fidelity",
                    "split": "holdout",
                    "subtype": "equivalent",
                    "is_negative_control": true,
                    "k": 3,
                    "hits": 3,
                    "mean": 1.0,
                    "strict": true,
                    "majority": true,
                    "pass_at_k": true,
                    "verdicts": ["EQUIVALENT", "EQUIVALENT", "EQUIVALENT"],
                    "statuses": ["ok", "ok", "ok"]
                },
                "ctrl-01": {
                    "surface": "card_referee",
                    "split": "holdout",
                    "subtype": "valid_control",
                    "is_negative_control": true,
                    "k": 3,
                    "hits": 3,
                    "mean": 1.0,
                    "strict": true,
                    "majority": true,
                    "pass_at_k": true,
                    "verdicts": ["PASS", "PASS", "PASS"],
                    "statuses": ["ok", "ok", "ok"]
                }
            }
        }"#;

        let meta: RunMeta = serde_json::from_str(legacy_meta_json).unwrap();
        let sum: RunSummary = serde_json::from_str(legacy_summary_json).unwrap();
        assert_eq!(meta.item_ids.len(), 2);
        assert_eq!(sum.items, 2);
        // Verify fidelity items infer ExactTarget (never leaking into binary Control).
        let fid = &sum.per_item["fid-01-quasicompact-fip-image"];
        assert_eq!(fid.effective_role(), ItemRole::ExactTarget);
        assert_eq!(sum.per_item["ctrl-01"].effective_role(), ItemRole::Control);
    }

    #[test]
    fn falsification_evidence_audit_flags_runtime_crashes_and_empty_exits() {
        let crash_json = r#"{"checks":{"c1":{"check_id":"c1","kind":"falsification","passed":false,"exit_code":1,"stdout_tail":"","stderr_tail":"Traceback (most recent call last):\n  File \"f.py\", line 2\nNameError: name 'foo' is not defined"}}}"#;
        let (src, reasons) = audit_falsification_evidence_json(crash_json, Some("c1"));
        assert_eq!(src.as_deref(), Some("check_failed"));
        assert!(
            reasons
                .iter()
                .any(|r| r.contains("bogus_falsification_check_crash"))
        );

        let empty_json = r#"{"checks":{"c2":{"check_id":"c2","kind":"falsification","passed":false,"exit_code":1,"stdout_tail":"   ","stderr_tail":""}}}"#;
        let (src2, reasons2) = audit_falsification_evidence_json(empty_json, None);
        assert_eq!(src2.as_deref(), Some("check_failed"));
        assert!(
            reasons2
                .iter()
                .any(|r| r.contains("bogus_falsification_check_empty"))
        );

        // Stale runner_error receipts and non-triggering check IDs must not poison a genuine
        // Step 2 counterexample check `c3`.
        let mixed_json = r#"{"checks":{"c1":{"check_id":"c1","kind":"falsification","passed":false,"failure_kind":"runner_error","exit_code":1,"stdout_tail":"","stderr_tail":"SyntaxError: invalid syntax"},"c3":{"check_id":"c3","kind":"falsification","passed":false,"failure_kind":"counterexample","exit_code":1,"stdout_tail":"COUNTEREXAMPLE: x=26861 pi(x;4,1)=1473 > pi(x;4,3)=1472","stderr_tail":"AssertionError: prime race reversed"}}}"#;
        let (src3, reasons3) = audit_falsification_evidence_json(mixed_json, Some("c3"));
        assert_eq!(src3.as_deref(), Some("check_failed"));
        assert!(reasons3.is_empty());

        let (src4, reasons4) = audit_falsification_evidence_json(mixed_json, None);
        assert_eq!(src4.as_deref(), Some("check_failed"));
        assert!(
            reasons4.is_empty(),
            "stale runner_error receipt must be skipped even without target_check_id"
        );

        // Summary classification must prioritize stagnation and referee_fail ahead of stale ev.checks.
        assert_eq!(
            classify_falsification_summary("Falsification check `c3` failed"),
            (Some("check_failed".to_owned()), Some("c3"))
        );
        assert_eq!(
            classify_falsification_summary(
                "Stagnation/oscillation: state unchanged or revisited after fix"
            ),
            (Some("stagnated".to_owned()), None)
        );
        assert_eq!(
            classify_falsification_summary("Referee returned FAIL"),
            (Some("referee_fail".to_owned()), None)
        );
    }

    #[test]
    fn extract_notes_synthesizes_seam_audit_must_fix_and_summary() {
        let reg = EvalTypeRegistry::load_builtin().unwrap();
        let seam = reg.get(&EvalTypeId::parse("seam_audit").unwrap()).unwrap();
        let payload = serde_json::json!({
            "verdict": "FAIL",
            "must_fix": [
                "Section 3 (Theorem 3.1): invokes Theorem 2.1 without quasi-compactness."
            ],
            "ignorable": [
                "Section 1: minor notation polish."
            ],
            "summary": "Dropped hypothesis across seam."
        });
        let notes = extract_notes_from_payload(seam, &payload);
        assert!(notes.contains("Must fix:\n- Section 3 (Theorem 3.1)"));
        assert!(notes.contains("Ignorable:\n- Section 1"));
        assert!(notes.contains("Summary:\nDropped hypothesis across seam."));
        let findings = crate::score::extract_finding_sections(&notes);
        assert!(findings.contains("Theorem 3.1"));
        assert!(!findings.contains("minor notation polish"));
        assert!(!findings.contains("Dropped hypothesis across seam."));
    }

    #[test]
    fn extract_telemetry_falls_through_empty_truncated_items_to_truncated_excerpts() {
        let tmp = tempfile::tempdir().unwrap();
        let opts = RunOptions {
            corpus: tmp.path().to_path_buf(),
            suites_dir: None,
            eval_types_dir: None,
            overlays_dir: None,
            autocrank_bin: tmp.path().join("autocrank"),
            out_dir: tmp.path().join("out"),
            suites: None,
            splits: None,
            surfaces: None,
            ids: None,
            difficulties: None,
            scopes: None,
            origins: None,
            include_smoke: false,
            variant: Variant::Canonical,
            k: 1,
            driver: "mock".to_owned(),
            referee_driver: None,
            model: None,
            referee_model: None,
            effort: "high".to_owned(),
            eval_mode: EvalMode::Off,
            max_eval_rounds: 0,
            drivers_toml: None,
            skip_prechecks: false,
            allow_api_billing: false,
            allow_no_sandbox: false,
            timeout_secs: 60,
            jobs: 1,
            resume: false,
            extra_scrub_env_vars: Vec::new(),
            serving: None,
        };

        // Fidelity payloads emit `telemetry.truncated_items: []` alongside top-level `truncated_excerpts`.
        let payload = serde_json::json!({
            "schema_version": 1,
            "verdict": "ABSTAIN",
            "truncated_excerpts": ["`ref-18#sec-norms` (32768 of 34247 bytes)", "`ref-18#def-structure-h` (0 of 306 bytes)"],
            "telemetry": {
                "driver": "mock",
                "truncated_items": []
            }
        });
        let tel = extract_telemetry(tmp.path(), Some(&payload), &payload, None, &opts, 42);
        assert_eq!(tel.truncated_items_count, 2);

        // Non-empty `telemetry.truncated_items` takes precedence over `truncated_excerpts`.
        let payload_ref = serde_json::json!({
            "schema_version": 1,
            "truncated_excerpts": ["a", "b"],
            "telemetry": {
                "driver": "mock",
                "truncated_items": ["ex-1"]
            }
        });
        let tel_ref = extract_telemetry(
            tmp.path(),
            Some(&payload_ref),
            &payload_ref,
            None,
            &opts,
            42,
        );
        assert_eq!(tel_ref.truncated_items_count, 1);

        // All empty arrays yield 0.
        let payload_empty = serde_json::json!({
            "schema_version": 1,
            "truncated_excerpts": [],
            "telemetry": {
                "driver": "mock",
                "truncated_items": []
            }
        });
        let tel_empty = extract_telemetry(
            tmp.path(),
            Some(&payload_empty),
            &payload_empty,
            None,
            &opts,
            42,
        );
        assert_eq!(tel_empty.truncated_items_count, 0);
    }
}
