//! Declarative multi-runner, multi-model matrix sweep (`matrix.toml`).
//!
//! Compiles each target into an isolated `drivers.toml`, enforces billing policy from
//! the compiled target config (never driver name strings), preflights HTTP endpoints via
//! `autocrank doctor --probe --json`, executes each `(target, slice)` cell, and runs
//! paired comparisons.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::compare::format_comparison;
use crate::eval_type::EvalTypeId;
use crate::materialize::{
    build_isolated_env_with_scrub, run_command_capture, write_isolated_config,
};
use crate::runner::{
    EvalMode, RunOptions, RunSummary, ServingMeta, check_quota_billing_preflight, run_suite,
};
use crate::schema::{Split, Variant};
use crate::taxonomy::{Difficulty, ItemOrigin, ItemScope};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MatrixDriverKind {
    OpenaiCompat,
    Anthropic,
    Cli,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct MatrixDefaults {
    #[serde(default)]
    pub corpus: Option<PathBuf>,
    #[serde(default)]
    pub suites_dir: Option<PathBuf>,
    #[serde(default)]
    pub eval_types_dir: Option<PathBuf>,
    #[serde(default)]
    pub overlays_dir: Option<PathBuf>,
    #[serde(default)]
    pub autocrank_bin: Option<PathBuf>,
    #[serde(default)]
    pub k: Option<usize>,
    #[serde(default)]
    pub jobs: Option<usize>,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    #[serde(default)]
    pub effort: Option<String>,
    #[serde(default)]
    pub eval_mode: Option<EvalMode>,
    #[serde(default)]
    pub max_eval_rounds: Option<u32>,
    #[serde(default)]
    pub variant: Option<Variant>,
    #[serde(default)]
    pub include_smoke: Option<bool>,
    #[serde(default)]
    pub skip_prechecks: Option<bool>,
    #[serde(default)]
    pub referee_driver: Option<String>,
    #[serde(default)]
    pub referee_model: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MatrixTarget {
    pub name: String,
    pub driver: String,
    #[serde(default)]
    pub kind: Option<MatrixDriverKind>,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub api_key_env: Option<String>,
    #[serde(default)]
    pub billing_exempt: bool,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub max_tokens: Option<u32>,
    #[serde(default)]
    pub stream: Option<bool>,
    #[serde(default)]
    pub read_timeout_secs: Option<u64>,
    #[serde(default)]
    pub temperature: Option<f32>,
    #[serde(default)]
    pub seed: Option<u64>,
    #[serde(default)]
    pub reasoning_effort_mode: Option<String>,
    #[serde(default)]
    pub max_tokens_param: Option<String>,
    #[serde(default)]
    pub extra_body: Option<BTreeMap<String, toml::Value>>,
    #[serde(default)]
    pub cmd: Vec<String>,
    #[serde(default)]
    pub stdin_prompt: Option<bool>,
    #[serde(default)]
    pub effort: Option<String>,
    #[serde(default)]
    pub eval_mode: Option<EvalMode>,
    #[serde(default)]
    pub max_eval_rounds: Option<u32>,
    #[serde(default)]
    pub k: Option<usize>,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    #[serde(default)]
    pub referee_driver: Option<String>,
    #[serde(default)]
    pub referee_model: Option<String>,
    #[serde(default)]
    pub engine: Option<String>,
    #[serde(default)]
    pub quantization: Option<String>,
    #[serde(default)]
    pub context_length: Option<u64>,
    #[serde(default)]
    pub hardware: Option<String>,
    #[serde(default)]
    pub serving_extra: BTreeMap<String, toml::Value>,
    #[serde(default)]
    pub skip_probe: bool,
}

impl MatrixTarget {
    /// Build a sanitized `ServingMeta` omitting `base_url`, `cmd`, and `api_key_env`.
    #[must_use]
    pub fn sanitized_serving_meta(&self, defaults: &MatrixDefaults) -> Option<ServingMeta> {
        let driver_kind = self.kind.map(|k| match k {
            MatrixDriverKind::OpenaiCompat => "openai_compat".to_owned(),
            MatrixDriverKind::Anthropic => "anthropic".to_owned(),
            MatrixDriverKind::Cli => "cli".to_owned(),
        });
        let extra: BTreeMap<String, Value> = self
            .serving_extra
            .iter()
            .filter_map(|(k, v)| serde_json::to_value(v).ok().map(|jv| (k.clone(), jv)))
            .collect();
        let meta = ServingMeta {
            driver_kind,
            engine: self.engine.clone(),
            quantization: self.quantization.clone(),
            context_length: self.context_length,
            hardware: self.hardware.clone(),
            temperature: self.temperature,
            seed: self.seed,
            max_tokens: self.max_tokens,
            stream: self.stream,
            reasoning_effort_mode: self.reasoning_effort_mode.clone(),
            referee_driver: self
                .referee_driver
                .clone()
                .or_else(|| defaults.referee_driver.clone()),
            referee_model: self
                .referee_model
                .clone()
                .or_else(|| defaults.referee_model.clone()),
            extra,
        };
        (!meta.is_empty()).then_some(meta)
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct MatrixSlice {
    pub name: String,
    #[serde(default)]
    pub suite: Vec<String>,
    #[serde(default)]
    pub split: Vec<String>,
    #[serde(default, alias = "surface")]
    pub eval_type: Vec<String>,
    #[serde(default)]
    pub id: Vec<String>,
    #[serde(default)]
    pub difficulty: Vec<String>,
    #[serde(default)]
    pub scope: Vec<String>,
    #[serde(default)]
    pub origin: Vec<String>,
    #[serde(default)]
    pub include_smoke: Option<bool>,
    #[serde(default)]
    pub variant: Option<Variant>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MatrixComparison {
    pub baseline: String,
    pub candidate: String,
    #[serde(default)]
    pub slices: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct MatrixConfig {
    pub schema_version: u32,
    #[serde(default)]
    pub defaults: MatrixDefaults,
    #[serde(default)]
    pub targets: Vec<MatrixTarget>,
    #[serde(default)]
    pub slices: Vec<MatrixSlice>,
    #[serde(default)]
    pub comparisons: Vec<MatrixComparison>,
}

#[derive(Debug, Clone)]
pub struct MatrixRunOptions {
    pub matrix_path: PathBuf,
    pub out_dir: PathBuf,
    pub autocrank_bin_override: Option<PathBuf>,
    pub allow_api_billing: bool,
    pub allow_lan_exempt: bool,
    pub allow_no_sandbox: bool,
    pub skip_probe: bool,
    pub dry_run: bool,
    pub resume: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixCellSummary {
    pub slice: String,
    pub target: String,
    pub driver: String,
    pub model: Option<String>,
    pub out_dir: String,
    pub items: usize,
    pub trials: usize,
    pub overall_rate: f64,
    pub buggy_catch_rate: f64,
    pub control_fpr_rate: f64,
    pub total_wall_ms: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MatrixReport {
    pub cells: Vec<MatrixCellSummary>,
    pub comparisons: Vec<String>,
}

/// Clean loopback check matching `autocrank`'s `is_clean_loopback_base_url`.
///
/// Allows strictly `http://127.0.0.1[:port][/...]`, `http://localhost[:port][/...]`,
/// or `http://[::1][:port][/...]` (also `https://` for local TLS), rejecting userinfo (`@`),
/// `localhost.evil.com`, and non-loopback hosts.
#[must_use]
pub fn is_clean_loopback_url(raw: &str) -> bool {
    let trimmed = raw.trim();
    let rest = if let Some(r) = trimmed.strip_prefix("http://") {
        r
    } else if let Some(r) = trimmed.strip_prefix("https://") {
        r
    } else {
        return false;
    };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return false;
    }
    let host = if let Some(after_lbracket) = authority.strip_prefix('[') {
        let Some((ipv6, tail)) = after_lbracket.split_once(']') else {
            return false;
        };
        if !tail.is_empty() && !tail.starts_with(':') {
            return false;
        }
        ipv6
    } else {
        authority.split(':').next().unwrap_or_default()
    };
    host.eq_ignore_ascii_case("localhost") || host == "127.0.0.1" || host == "::1"
}

/// Enforce strict billing policy from a compiled `MatrixTarget` (never from driver names alone).
pub fn check_target_billing_policy(
    target: &MatrixTarget,
    allow_api_billing: bool,
    allow_lan_exempt: bool,
) -> Result<()> {
    match target.kind {
        Some(MatrixDriverKind::OpenaiCompat | MatrixDriverKind::Anthropic) => {
            let base_url = target.base_url.as_deref().unwrap_or_default();
            let loopback = is_clean_loopback_url(base_url);
            let has_key = target
                .api_key_env
                .as_deref()
                .is_some_and(|s| !s.trim().is_empty());

            if loopback && !has_key {
                // Keyless clean loopback server: always allowed without billing opt-in.
                return Ok(());
            }
            if target.billing_exempt {
                if allow_lan_exempt || allow_api_billing {
                    return Ok(());
                }
                bail!(
                    "matrix target `{}` sets `billing_exempt = true` on {} (`{base_url}`); pass `--allow-lan-exempt` or `--allow-api-billing` on CLI to authorize it.",
                    target.name,
                    if loopback {
                        "a keyed loopback endpoint"
                    } else {
                        "a non-loopback endpoint"
                    }
                );
            }
            if !allow_api_billing {
                bail!(
                    "matrix target `{}` (`{base_url}`) is a metered/keyed HTTP endpoint; pass `--allow-api-billing` explicitly on CLI to opt in.",
                    target.name
                );
            }
            Ok(())
        }
        Some(MatrixDriverKind::Cli) => {
            if target.cmd.is_empty() {
                bail!(
                    "matrix target `{}` has kind = \"cli\" but empty `cmd`",
                    target.name
                );
            }
            Ok(())
        }
        None => check_quota_billing_preflight(&target.driver, allow_api_billing),
    }
}

/// Compile a `MatrixTarget` into an isolated `drivers.toml` string (when `kind` is declared).
pub fn compile_target_drivers_toml(target: &MatrixTarget) -> Result<Option<String>> {
    let Some(kind) = target.kind else {
        return Ok(None);
    };
    let mut table = toml::map::Map::new();
    match kind {
        MatrixDriverKind::OpenaiCompat => {
            let base_url = target.base_url.as_deref().ok_or_else(|| {
                anyhow!(
                    "matrix target `{}` (openai_compat) requires `base_url`",
                    target.name
                )
            })?;
            table.insert("kind".into(), toml::Value::String("openai_compat".into()));
            table.insert("base_url".into(), toml::Value::String(base_url.to_owned()));
            if let Some(env_var) = &target.api_key_env
                && !env_var.trim().is_empty()
            {
                table.insert("api_key_env".into(), toml::Value::String(env_var.clone()));
            }
            if target.billing_exempt {
                table.insert("billing_exempt".into(), toml::Value::Boolean(true));
            }
            if let Some(m) = &target.model {
                table.insert("model".into(), toml::Value::String(m.clone()));
            }
            if let Some(mt) = target.max_tokens {
                table.insert("max_tokens".into(), toml::Value::Integer(i64::from(mt)));
            }
            if let Some(stream) = target.stream {
                table.insert("stream".into(), toml::Value::Boolean(stream));
            }
            if let Some(rt) = target.read_timeout_secs {
                table.insert(
                    "read_timeout_secs".into(),
                    toml::Value::Integer(i64::try_from(rt).unwrap_or(600)),
                );
            }
            if let Some(temp) = target.temperature {
                table.insert("temperature".into(), toml::Value::Float(f64::from(temp)));
            }
            if let Some(seed) = target.seed {
                table.insert(
                    "seed".into(),
                    toml::Value::Integer(i64::try_from(seed).unwrap_or(i64::MAX)),
                );
            }
            if let Some(rem) = &target.reasoning_effort_mode {
                table.insert(
                    "reasoning_effort_mode".into(),
                    toml::Value::String(rem.clone()),
                );
            }
            if let Some(mtp) = &target.max_tokens_param {
                table.insert("max_tokens_param".into(), toml::Value::String(mtp.clone()));
            }
            if let Some(extra) = &target.extra_body {
                let mut eb = toml::map::Map::new();
                for (k, v) in extra {
                    eb.insert(k.clone(), v.clone());
                }
                table.insert("extra_body".into(), toml::Value::Table(eb));
            }
        }
        MatrixDriverKind::Anthropic => {
            let base_url = target.base_url.as_deref().ok_or_else(|| {
                anyhow!(
                    "matrix target `{}` (anthropic) requires `base_url`",
                    target.name
                )
            })?;
            table.insert("kind".into(), toml::Value::String("anthropic".into()));
            table.insert("base_url".into(), toml::Value::String(base_url.to_owned()));
            if let Some(env_var) = &target.api_key_env
                && !env_var.trim().is_empty()
            {
                table.insert("api_key_env".into(), toml::Value::String(env_var.clone()));
            }
            if let Some(m) = &target.model {
                table.insert("model".into(), toml::Value::String(m.clone()));
            }
            if let Some(mt) = target.max_tokens {
                table.insert("max_tokens".into(), toml::Value::Integer(i64::from(mt)));
            }
        }
        MatrixDriverKind::Cli => {
            table.insert("kind".into(), toml::Value::String("cli".into()));
            table.insert(
                "cmd".into(),
                toml::Value::Array(
                    target
                        .cmd
                        .iter()
                        .map(|s| toml::Value::String(s.clone()))
                        .collect(),
                ),
            );
            if let Some(sp) = target.stdin_prompt {
                table.insert("stdin_prompt".into(), toml::Value::Boolean(sp));
            }
        }
    }

    let mut drivers = toml::map::Map::new();
    drivers.insert(target.driver.clone(), toml::Value::Table(table));
    let mut root = toml::map::Map::new();
    root.insert("drivers".into(), toml::Value::Table(drivers));
    let rendered = toml::to_string_pretty(&toml::Value::Table(root))
        .with_context(|| format!("serialize drivers.toml for target `{}`", target.name))?;
    Ok(Some(rendered))
}

/// Preflight an HTTP matrix target via `autocrank doctor --probe --json` (zero `reqwest` dep).
pub fn probe_matrix_target(
    autocrank_bin: &Path,
    target: &MatrixTarget,
    drivers_toml: Option<&str>,
    allow_api_billing: bool,
) -> Result<()> {
    if target.skip_probe
        || !matches!(
            target.kind,
            Some(MatrixDriverKind::OpenaiCompat | MatrixDriverKind::Anthropic)
        )
    {
        return Ok(());
    }
    let tmp = tempfile::Builder::new()
        .prefix(&format!("ac-eval-probe-{}-", target.name))
        .tempdir()?;
    let config_dir = tmp.path().join("config");
    let spool_dir = tmp.path().join("spools");
    fs::create_dir_all(&spool_dir)?;
    write_isolated_config(&config_dir, "off", 0, drivers_toml, allow_api_billing)?;
    let extra_scrub: Vec<String> = if target.billing_exempt {
        Vec::new()
    } else {
        target.api_key_env.iter().cloned().collect()
    };
    let env_map =
        build_isolated_env_with_scrub(&config_dir, &spool_dir, allow_api_billing, &extra_scrub);

    let out = run_command_capture(
        autocrank_bin,
        &[
            "doctor".to_owned(),
            "--probe".to_owned(),
            "--json".to_owned(),
        ],
        None,
        Some(&env_map),
        Some(Duration::from_secs(30)),
    )?;
    if out.timed_out {
        bail!(
            "doctor --probe timed out for matrix target `{}`",
            target.name
        );
    }
    let parsed: Value = serde_json::from_str(out.stdout.trim()).with_context(|| {
        format!(
            "failed parsing `autocrank doctor --probe --json` for target `{}` (exit {:?}):\nstdout:\n{}\nstderr:\n{}",
            target.name, out.exit_code, out.stdout, out.stderr
        )
    })?;
    let drivers = parsed
        .get("drivers")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            anyhow!(
                "doctor --probe --json missing `drivers` array for target `{}`",
                target.name
            )
        })?;
    let entry = drivers
        .iter()
        .find(|d| d.get("name").and_then(Value::as_str) == Some(target.driver.as_str()))
        .ok_or_else(|| {
            anyhow!(
                "driver `{}` missing from `autocrank doctor --probe --json` output",
                target.driver
            )
        })?;
    let runnable = entry
        .get("runnable")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let auth_ok = entry
        .get("auth_ok")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    if !runnable || !auth_ok {
        let err_msg = entry
            .get("auth_status")
            .and_then(Value::as_str)
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("endpoint unreachable");
        bail!(
            "preflight probe failed for matrix target `{}` (`{}`): {err_msg}",
            target.name,
            target.base_url.as_deref().unwrap_or(&target.driver)
        );
    }
    if let Some(warnings) = entry.get("probe_warnings").and_then(Value::as_array) {
        for w in warnings.iter().filter_map(Value::as_str) {
            eprintln!("[matrix probe warning: {}] {w}", target.name);
        }
    }
    Ok(())
}

fn resolve_rel_path(base_dir: &Path, path: &Path) -> PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        let rel_to_matrix = base_dir.join(path);
        if rel_to_matrix.exists() {
            rel_to_matrix
        } else if path.exists() {
            path.to_path_buf()
        } else {
            rel_to_matrix
        }
    }
}

pub fn load_matrix_config(path: &Path) -> Result<MatrixConfig> {
    let raw = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    let cfg: MatrixConfig =
        toml::from_str(&raw).with_context(|| format!("parse {}", path.display()))?;
    if cfg.schema_version != 1 {
        bail!(
            "{}: unsupported matrix schema_version={} (expected 1)",
            path.display(),
            cfg.schema_version
        );
    }
    if cfg.targets.is_empty() {
        bail!(
            "{}: matrix requires at least one `[[targets]]` entry",
            path.display()
        );
    }
    if cfg.slices.is_empty() {
        bail!(
            "{}: matrix requires at least one `[[slices]]` entry",
            path.display()
        );
    }
    let mut target_names = BTreeSet::new();
    for t in &cfg.targets {
        if t.name.trim().is_empty() || !target_names.insert(t.name.clone()) {
            bail!(
                "{}: duplicate or empty target name `{}`",
                path.display(),
                t.name
            );
        }
    }
    let mut slice_names = BTreeSet::new();
    for s in &cfg.slices {
        if s.name.trim().is_empty() || !slice_names.insert(s.name.clone()) {
            bail!(
                "{}: duplicate or empty slice name `{}`",
                path.display(),
                s.name
            );
        }
    }
    for cmp in &cfg.comparisons {
        if !target_names.contains(&cmp.baseline) {
            bail!(
                "{}: comparison baseline `{}` not found in targets",
                path.display(),
                cmp.baseline
            );
        }
        if !target_names.contains(&cmp.candidate) {
            bail!(
                "{}: comparison candidate `{}` not found in targets",
                path.display(),
                cmp.candidate
            );
        }
    }
    Ok(cfg)
}

/// Execute a `matrix.toml` sweep across all `(slice, target)` pairs and emit a combined report.
pub fn run_matrix(opts: &MatrixRunOptions) -> Result<MatrixReport> {
    let abs_matrix = fs::canonicalize(&opts.matrix_path)
        .with_context(|| format!("matrix file not found: {}", opts.matrix_path.display()))?;
    let base_dir = abs_matrix.parent().unwrap_or_else(|| Path::new("."));
    let cfg = load_matrix_config(&abs_matrix)?;

    let autocrank_bin = opts
        .autocrank_bin_override
        .clone()
        .or_else(|| {
            cfg.defaults
                .autocrank_bin
                .as_ref()
                .map(|p| resolve_rel_path(base_dir, p))
        })
        .ok_or_else(|| {
            anyhow!("autocrank_bin must be specified via `--autocrank-bin` or `[defaults].autocrank_bin`")
        })?;
    let corpus = cfg
        .defaults
        .corpus
        .as_ref()
        .map(|p| resolve_rel_path(base_dir, p))
        .unwrap_or_else(|| base_dir.join("corpus"));
    let suites_dir = cfg
        .defaults
        .suites_dir
        .as_ref()
        .map(|p| resolve_rel_path(base_dir, p));
    let eval_types_dir = cfg
        .defaults
        .eval_types_dir
        .as_ref()
        .map(|p| resolve_rel_path(base_dir, p));
    let overlays_dir = cfg
        .defaults
        .overlays_dir
        .as_ref()
        .map(|p| resolve_rel_path(base_dir, p));

    if !corpus.is_dir() && !suites_dir.as_ref().is_some_and(|p| p.is_dir()) {
        bail!(
            "matrix corpus directory not found: {} (checked relative to {} and current working directory)",
            corpus.display(),
            base_dir.display()
        );
    }

    // 1. Validate billing policies and compile isolated drivers.toml for every target upfront.
    let mut compiled_drivers: BTreeMap<String, Option<String>> = BTreeMap::new();
    for target in &cfg.targets {
        check_target_billing_policy(target, opts.allow_api_billing, opts.allow_lan_exempt)?;
        let toml_text = compile_target_drivers_toml(target)?;
        compiled_drivers.insert(target.name.clone(), toml_text);
    }

    if !opts.dry_run && !opts.skip_probe {
        for target in &cfg.targets {
            let toml_text = compiled_drivers
                .get(&target.name)
                .and_then(Option::as_deref);
            probe_matrix_target(&autocrank_bin, target, toml_text, opts.allow_api_billing)?;
        }
    }

    fs::create_dir_all(&opts.out_dir)
        .with_context(|| format!("create matrix out_dir {}", opts.out_dir.display()))?;
    let out_dir = fs::canonicalize(&opts.out_dir)?;

    let mut cells = Vec::new();
    let mut cell_dirs: BTreeMap<(String, String), PathBuf> = BTreeMap::new();

    for slice in &cfg.slices {
        let suites = (!slice.suite.is_empty()).then(|| slice.suite.iter().cloned().collect());
        let splits = if slice.split.is_empty() {
            None
        } else {
            let mut set = BTreeSet::new();
            for s in &slice.split {
                set.insert(Split::parse(s)?);
            }
            Some(set)
        };
        let surfaces = if slice.eval_type.is_empty() {
            None
        } else {
            let mut set = BTreeSet::new();
            for et in &slice.eval_type {
                set.insert(EvalTypeId::parse(et)?);
            }
            Some(set)
        };
        let ids = (!slice.id.is_empty()).then(|| slice.id.iter().cloned().collect());
        let difficulties = if slice.difficulty.is_empty() {
            None
        } else {
            let mut set = BTreeSet::new();
            for d in &slice.difficulty {
                set.insert(Difficulty::parse(d)?);
            }
            Some(set)
        };
        let scopes = if slice.scope.is_empty() {
            None
        } else {
            let mut set = BTreeSet::new();
            for sc in &slice.scope {
                set.insert(ItemScope::parse(sc)?);
            }
            Some(set)
        };
        let origins = if slice.origin.is_empty() {
            None
        } else {
            let mut set = BTreeSet::new();
            for or_val in &slice.origin {
                set.insert(ItemOrigin::parse(or_val)?);
            }
            Some(set)
        };

        for target in &cfg.targets {
            let cell_out = out_dir.join(&slice.name).join(&target.name);
            cell_dirs.insert((slice.name.clone(), target.name.clone()), cell_out.clone());

            if opts.dry_run {
                println!(
                    "[dry-run] slice={} target={} driver={} model={} out={}",
                    slice.name,
                    target.name,
                    target.driver,
                    target.model.as_deref().unwrap_or("default"),
                    cell_out.display()
                );
                continue;
            }

            let drivers_path = if let Some(Some(body)) = compiled_drivers.get(&target.name) {
                fs::create_dir_all(&cell_out)?;
                let p = cell_out.join("compiled_drivers.toml");
                fs::write(&p, body)?;
                Some(p)
            } else {
                None
            };

            let extra_scrub: Vec<String> = if target.billing_exempt {
                Vec::new()
            } else {
                target.api_key_env.iter().cloned().collect()
            };
            let run_opts = RunOptions {
                corpus: corpus.clone(),
                suites_dir: suites_dir.clone(),
                eval_types_dir: eval_types_dir.clone(),
                overlays_dir: overlays_dir.clone(),
                autocrank_bin: autocrank_bin.clone(),
                out_dir: cell_out.clone(),
                suites: suites.clone(),
                splits: splits.clone(),
                surfaces: surfaces.clone(),
                ids: ids.clone(),
                difficulties: difficulties.clone(),
                scopes: scopes.clone(),
                origins: origins.clone(),
                include_smoke: slice
                    .include_smoke
                    .or(cfg.defaults.include_smoke)
                    .unwrap_or(false),
                variant: slice
                    .variant
                    .or(cfg.defaults.variant)
                    .unwrap_or(Variant::Canonical),
                k: target.k.or(cfg.defaults.k).unwrap_or(1),
                driver: target.driver.clone(),
                referee_driver: target
                    .referee_driver
                    .clone()
                    .or_else(|| cfg.defaults.referee_driver.clone()),
                model: target.model.clone(),
                referee_model: target
                    .referee_model
                    .clone()
                    .or_else(|| cfg.defaults.referee_model.clone()),
                effort: target
                    .effort
                    .clone()
                    .or_else(|| cfg.defaults.effort.clone())
                    .unwrap_or_else(|| "high".to_owned()),
                eval_mode: target
                    .eval_mode
                    .or(cfg.defaults.eval_mode)
                    .unwrap_or(EvalMode::Auto),
                max_eval_rounds: target
                    .max_eval_rounds
                    .or(cfg.defaults.max_eval_rounds)
                    .unwrap_or(3),
                drivers_toml: drivers_path,
                skip_prechecks: cfg.defaults.skip_prechecks.unwrap_or(false),
                allow_api_billing: opts.allow_api_billing,
                allow_no_sandbox: opts.allow_no_sandbox,
                timeout_secs: target
                    .timeout_secs
                    .or(cfg.defaults.timeout_secs)
                    .unwrap_or(960),
                jobs: cfg.defaults.jobs.unwrap_or(1),
                resume: opts.resume,
                extra_scrub_env_vars: extra_scrub,
                serving: target.sanitized_serving_meta(&cfg.defaults),
            };

            println!(
                "\n=== Matrix cell: slice={} target={} ===",
                slice.name, target.name
            );
            let summary: RunSummary = run_suite(&run_opts)?;
            cells.push(MatrixCellSummary {
                slice: slice.name.clone(),
                target: target.name.clone(),
                driver: target.driver.clone(),
                model: target.model.clone(),
                out_dir: cell_out.to_string_lossy().into_owned(),
                items: summary.items,
                trials: summary.trials,
                overall_rate: summary.overall_majority.rate,
                buggy_catch_rate: summary.buggy_catch_majority.rate,
                control_fpr_rate: summary.control_fpr_majority.rate,
                total_wall_ms: summary.total_wall_ms,
            });
        }
    }

    let mut comparisons = Vec::new();
    if !opts.dry_run {
        for cmp in &cfg.comparisons {
            let target_slices: Vec<&str> = if cmp.slices.is_empty() {
                cfg.slices.iter().map(|s| s.name.as_str()).collect()
            } else {
                cmp.slices.iter().map(String::as_str).collect()
            };
            for slice_name in target_slices {
                if let (Some(dir_a), Some(dir_b)) = (
                    cell_dirs.get(&(slice_name.to_owned(), cmp.baseline.clone())),
                    cell_dirs.get(&(slice_name.to_owned(), cmp.candidate.clone())),
                ) {
                    let md = format_comparison(dir_a, dir_b, 10_000, 0)?;
                    comparisons.push(format!("## Slice `{slice_name}`\n\n{md}"));
                }
            }
        }
    }

    let report = MatrixReport { cells, comparisons };
    if !opts.dry_run {
        fs::write(
            out_dir.join("matrix_summary.json"),
            format!("{}\n", serde_json::to_string_pretty(&report)?),
        )?;
        let mut md = String::from("# Matrix Sweep Report\n\n");
        md.push_str("| Slice | Target | Driver | Model | Items | Overall | Buggy Catch | Control FPR | Wall (s) |\n");
        md.push_str("| :--- | :--- | :--- | :--- | ---: | ---: | ---: | ---: | ---: |\n");
        for c in &report.cells {
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} | {:.1}% | {:.1}% | {:.1}% | {:.1} |\n",
                c.slice,
                c.target,
                c.driver,
                c.model.as_deref().unwrap_or("default"),
                c.items,
                100.0 * c.overall_rate,
                100.0 * c.buggy_catch_rate,
                100.0 * c.control_fpr_rate,
                (c.total_wall_ms as f64) / 1000.0
            ));
        }
        for cmp_md in &report.comparisons {
            md.push_str("\n---\n\n");
            md.push_str(cmp_md);
            md.push('\n');
        }
        fs::write(out_dir.join("report.md"), md)?;
    }

    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mk_http_target(
        base_url: &str,
        api_key_env: Option<&str>,
        billing_exempt: bool,
    ) -> MatrixTarget {
        MatrixTarget {
            name: "t1".to_owned(),
            driver: "local-test".to_owned(),
            kind: Some(MatrixDriverKind::OpenaiCompat),
            base_url: Some(base_url.to_owned()),
            api_key_env: api_key_env.map(str::to_owned),
            billing_exempt,
            model: Some("demo".to_owned()),
            max_tokens: None,
            stream: Some(true),
            read_timeout_secs: None,
            temperature: None,
            seed: None,
            reasoning_effort_mode: None,
            max_tokens_param: None,
            extra_body: None,
            cmd: Vec::new(),
            stdin_prompt: None,
            effort: None,
            eval_mode: None,
            max_eval_rounds: None,
            k: None,
            timeout_secs: None,
            referee_driver: None,
            referee_model: None,
            engine: None,
            quantization: None,
            context_length: None,
            hardware: None,
            serving_extra: BTreeMap::new(),
            skip_probe: false,
        }
    }

    #[test]
    fn loopback_and_billing_policy_enforced_strictly() {
        assert!(is_clean_loopback_url("http://127.0.0.1:8080/v1"));
        assert!(is_clean_loopback_url("http://localhost:11434/v1"));
        assert!(is_clean_loopback_url("http://[::1]:8000/v1"));
        assert!(!is_clean_loopback_url("http://localhost.evil.com/v1"));
        assert!(!is_clean_loopback_url("http://127.0.0.1@openrouter.ai/v1"));
        assert!(!is_clean_loopback_url("https://openrouter.ai/api/v1"));

        // 1. Keyless clean loopback: auto-allowed.
        let local = mk_http_target("http://127.0.0.1:8080/v1", None, false);
        assert!(check_target_billing_policy(&local, false, false).is_ok());

        // 2. Keyed loopback proxy without billing_exempt: requires --allow-api-billing.
        let keyed_local = mk_http_target("http://127.0.0.1:8000/v1", Some("OPENAI_API_KEY"), false);
        assert!(check_target_billing_policy(&keyed_local, false, false).is_err());
        assert!(check_target_billing_policy(&keyed_local, false, true).is_err());
        assert!(check_target_billing_policy(&keyed_local, true, false).is_ok());

        // 3. LAN GPU with billing_exempt = true: requires --allow-lan-exempt or --allow-api-billing.
        let lan = mk_http_target("http://192.168.1.50:8080/v1", None, true);
        assert!(check_target_billing_policy(&lan, false, false).is_err());
        assert!(check_target_billing_policy(&lan, false, true).is_ok());
        assert!(check_target_billing_policy(&lan, true, false).is_ok());

        // 4. Remote cloud gateway (OpenRouter): strictly requires --allow-api-billing.
        let cloud = mk_http_target(
            "https://openrouter.ai/api/v1",
            Some("OPENROUTER_API_KEY"),
            false,
        );
        assert!(check_target_billing_policy(&cloud, false, false).is_err());
        assert!(check_target_billing_policy(&cloud, false, true).is_err());
        assert!(check_target_billing_policy(&cloud, true, false).is_ok());
    }

    #[test]
    fn compile_target_drivers_toml_emits_valid_autocrank_config() {
        let mut target = mk_http_target("http://127.0.0.1:8080/v1", None, false);
        target.temperature = Some(0.2);
        target.seed = Some(42);
        target.reasoning_effort_mode = Some("openrouter".to_owned());
        let toml_text = compile_target_drivers_toml(&target).unwrap().unwrap();
        assert!(toml_text.contains("[drivers.local-test]"));
        assert!(toml_text.contains("kind = \"openai_compat\""));
        assert!(toml_text.contains("base_url = \"http://127.0.0.1:8080/v1\""));
        assert!(toml_text.contains("reasoning_effort_mode = \"openrouter\""));
    }
}
