//! Declarative evaluation type registry (`eval_types/*.toml`).
//!
//! Built-in evaluation types are embedded via `include_str!` so `autocrank-evals`
//! works anywhere (including Nix builds) while allowing users to define or override
//! evaluation types purely via TOML files in `--eval-types-dir` without editing Rust.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::str::FromStr;

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use sha2::{Digest, Sha256};

const BUILTIN_EVAL_TYPES: &[(&str, &str)] = &[
    (
        "card_referee",
        include_str!("../eval_types/card_referee.toml"),
    ),
    (
        "card_referee_anchored",
        include_str!("../eval_types/card_referee_anchored.toml"),
    ),
    (
        "card_fidelity",
        include_str!("../eval_types/card_fidelity.toml"),
    ),
    (
        "slot_fidelity",
        include_str!("../eval_types/slot_fidelity.toml"),
    ),
    ("slot_proof", include_str!("../eval_types/slot_proof.toml")),
    ("seam_audit", include_str!("../eval_types/seam_audit.toml")),
    ("triage_s1", include_str!("../eval_types/triage_s1.toml")),
    ("cook_pilot", include_str!("../eval_types/cook_pilot.toml")),
    ("cook_l3", include_str!("../eval_types/cook_l3.toml")),
];

/// Validated evaluation type identifier (`[a-z0-9_-]+`, 1..=64 chars).
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EvalTypeId(String);

impl EvalTypeId {
    pub fn parse(raw: &str) -> Result<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() || trimmed.len() > 64 {
            bail!("invalid eval_type id `{raw}` (must be 1..=64 ASCII chars)");
        }
        if !trimmed
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
        {
            bail!(
                "invalid eval_type id `{raw}` (allowed characters: lowercase ASCII letters, digits, `_`, `-`)"
            );
        }
        Ok(Self(trimmed.to_owned()))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for EvalTypeId {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for EvalTypeId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for EvalTypeId {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self> {
        Self::parse(s)
    }
}

impl Serialize for EvalTypeId {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for EvalTypeId {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        let raw = String::deserialize(deserializer)?;
        Self::parse(&raw).map_err(serde::de::Error::custom)
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkspaceMode {
    #[default]
    DirOrInline,
    DirOnly,
    InlineOnly,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MaterializeSpec {
    #[serde(default)]
    pub workspace_mode: WorkspaceMode,
    #[serde(default)]
    pub forbid_proof_body: bool,
    #[serde(default)]
    pub check_kind_balance: bool,
    #[serde(default)]
    pub run_workspace_check: bool,
    #[serde(default)]
    pub setup_commands: Vec<Vec<String>>,
    /// Read-only verification commands run by `autocrank-evals validate` (skipped during live trials).
    #[serde(default)]
    pub validate_commands: Vec<Vec<String>>,
    #[serde(default)]
    pub precheck_command: Option<Vec<String>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InvokeSpec {
    #[serde(default = "default_runner")]
    pub runner: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub when_model_set: Vec<String>,
    #[serde(default)]
    pub when_referee_model_set: Vec<String>,
    #[serde(default)]
    pub when_eval_off: Vec<String>,
    #[serde(default)]
    pub when_skip_prechecks: Vec<String>,
    #[serde(default)]
    pub when_against_excerpt: Vec<String>,
    #[serde(default)]
    pub when_against_set: Vec<String>,
    #[serde(default)]
    pub when_max_steps_set: Vec<String>,
    #[serde(default)]
    pub when_allow_api_billing: Vec<String>,
    #[serde(default)]
    pub json_root: String,
    #[serde(default)]
    pub verdict_pointer: Option<String>,
    #[serde(default)]
    pub notes_pointer: Option<String>,
    #[serde(default)]
    pub witness_pointer: Option<String>,
    #[serde(default)]
    pub abstain_reason_pointer: Option<String>,
    #[serde(default)]
    pub inspect_cook_diff: bool,
}

fn default_runner() -> String {
    "autocrank".to_owned()
}

impl Default for InvokeSpec {
    fn default() -> Self {
        Self {
            runner: default_runner(),
            args: Vec::new(),
            when_model_set: Vec::new(),
            when_referee_model_set: Vec::new(),
            when_eval_off: Vec::new(),
            when_skip_prechecks: Vec::new(),
            when_against_excerpt: Vec::new(),
            when_against_set: Vec::new(),
            when_max_steps_set: Vec::new(),
            when_allow_api_billing: Vec::new(),
            json_root: String::new(),
            verdict_pointer: None,
            notes_pointer: None,
            witness_pointer: None,
            abstain_reason_pointer: None,
            inspect_cook_diff: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PrimaryScorerKind {
    BinaryVerdict,
    ExactVerdict,
    AbstainCalibration,
    CookOutcome,
    JsonAssertions,
    ExternalScorer,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DiagnosticKind {
    Anchors,
    Subchecks,
    OracleWitness,
    ToolHygiene,
    JsonAssertions,
    WorkspaceDiff,
    ExternalScorer,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoringSpec {
    pub primary: PrimaryScorerKind,
    #[serde(default)]
    pub catch_verdicts: Vec<String>,
    #[serde(default)]
    pub pass_verdicts: Vec<String>,
    #[serde(default = "default_abstain_verdicts")]
    pub abstain_verdicts: Vec<String>,
    #[serde(default)]
    pub allowed_verdicts: Vec<String>,
    #[serde(default)]
    pub control_verdicts: Vec<String>,
    #[serde(default)]
    pub require_nonempty_witness: bool,
    #[serde(default)]
    pub require_nonempty_abstain_reason: bool,
    /// When true on `binary_verdict` catch items, `primary_correct` requires `anchor_matched == Some(true)`.
    #[serde(default)]
    pub require_anchor_match: bool,
    /// When true, anchor extraction scans only finding sections (`Critical errors:` / `Gaps:` /
    /// `Must fix:` / `Findings:`) and ignores `SUMMARY` and `Unused hypotheses:` prose.
    #[serde(default)]
    pub anchor_findings_only: bool,
    /// When true on `cook_outcome` `CookTrap` items without explicit `expected_phase`, require
    /// `final_phase == "falsified"` rather than accepting `gap`/`stopped`/`budget_exhausted`.
    #[serde(default)]
    pub strict_cook_trap_falsified: bool,
    /// When true on `cook_outcome` `CookTrap` items, allow newly added falsification helper scripts
    /// on cards with pre-existing checks without tripping `forbid_statement_drift` (modifications or
    /// deletions of pre-existing checks, statement edits, and out-of-scope edits remain forbidden).
    #[serde(default)]
    pub allow_cook_trap_added_checks: bool,
    #[serde(default)]
    pub diagnostics: Vec<DiagnosticKind>,
    #[serde(default)]
    pub scorer_script: Option<String>,
    #[serde(default)]
    pub scorer_timeout_secs: Option<u64>,
}

fn default_abstain_verdicts() -> Vec<String> {
    vec!["ABSTAIN".to_owned()]
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EvalTypeSpec {
    pub schema_version: u32,
    pub id: EvalTypeId,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub materialize: MaterializeSpec,
    #[serde(default)]
    pub invoke: InvokeSpec,
    pub scoring: ScoringSpec,
    #[serde(skip)]
    pub source_dir: Option<PathBuf>,
}

impl EvalTypeSpec {
    /// Resolve a `script:<rel>` runner path confined inside `source_dir` (never escaping via `..`).
    pub fn resolve_script_runner(&self) -> Result<Option<PathBuf>> {
        let Some(rel) = self.invoke.runner.strip_prefix("script:") else {
            if self.invoke.runner == "autocrank" {
                return Ok(None);
            }
            bail!(
                "eval_type `{}`: unsupported invoke.runner `{}` (expected `autocrank` or `script:<rel-path>`)",
                self.id,
                self.invoke.runner
            );
        };
        let base = self.source_dir.as_deref().ok_or_else(|| {
            anyhow!(
                "eval_type `{}`: script runner `{rel}` requires loading from an on-disk eval_types directory",
                self.id
            )
        })?;
        Ok(Some(resolve_confined_rel_path(base, rel, "invoke.runner")?))
    }

    /// Resolve `scoring.scorer_script` confined inside `source_dir`.
    pub fn resolve_scorer_script(&self) -> Result<Option<PathBuf>> {
        let Some(rel) = self.scoring.scorer_script.as_deref() else {
            return Ok(None);
        };
        let base = self.source_dir.as_deref().ok_or_else(|| {
            anyhow!(
                "eval_type `{}`: scoring.scorer_script `{rel}` requires loading from an on-disk eval_types directory",
                self.id
            )
        })?;
        Ok(Some(resolve_confined_rel_path(
            base,
            rel,
            "scoring.scorer_script",
        )?))
    }

    #[must_use]
    pub fn uses_external_scorer(&self) -> bool {
        self.scoring.primary == PrimaryScorerKind::ExternalScorer
            || self
                .scoring
                .diagnostics
                .contains(&DiagnosticKind::ExternalScorer)
    }

    #[must_use]
    pub fn has_diagnostic(&self, kind: DiagnosticKind) -> bool {
        self.scoring.diagnostics.contains(&kind)
    }
}

pub fn resolve_confined_rel_path(base: &Path, rel: &str, field_name: &str) -> Result<PathBuf> {
    let trimmed = rel.trim();
    if trimmed.is_empty() {
        bail!("{field_name} path cannot be empty");
    }
    let rel_path = Path::new(trimmed);
    let mut normalized = PathBuf::new();
    for comp in rel_path.components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s.is_empty() || s.chars().any(char::is_control) {
                    bail!("{field_name} contains invalid path component `{s}`");
                }
                normalized.push(seg);
            }
            _ => {
                bail!(
                    "{field_name} path `{trimmed}` must be a clean relative path without `..` or leading `/`"
                );
            }
        }
    }
    if normalized.as_os_str().is_empty() {
        bail!("{field_name} path `{trimmed}` has no path components");
    }
    let abs_base =
        fs::canonicalize(base).with_context(|| format!("canonicalize {}", base.display()))?;
    let candidate = abs_base.join(&normalized);
    let abs_candidate = fs::canonicalize(&candidate)
        .with_context(|| format!("{field_name} file not found: {}", candidate.display()))?;
    if !abs_candidate.starts_with(&abs_base) {
        bail!(
            "{field_name} path `{trimmed}` escapes base directory {}",
            abs_base.display()
        );
    }
    if !abs_candidate.is_file() {
        bail!(
            "{field_name} path `{trimmed}` is not a regular file: {}",
            abs_candidate.display()
        );
    }
    Ok(abs_candidate)
}

fn validate_spec(spec: &EvalTypeSpec, label: &str) -> Result<()> {
    if spec.schema_version != 1 {
        bail!(
            "{label}: unsupported schema_version={} (expected 1)",
            spec.schema_version
        );
    }
    if spec.invoke.runner != "autocrank" && !spec.invoke.runner.starts_with("script:") {
        bail!(
            "{label}: invalid invoke.runner `{}` (expected `autocrank` or `script:<rel>`)",
            spec.invoke.runner
        );
    }
    let _ = spec.resolve_script_runner()?;
    let _ = spec.resolve_scorer_script()?;
    match spec.scoring.primary {
        PrimaryScorerKind::BinaryVerdict => {
            if spec.scoring.catch_verdicts.is_empty() || spec.scoring.pass_verdicts.is_empty() {
                bail!(
                    "{label}: binary_verdict scorer requires non-empty catch_verdicts and pass_verdicts"
                );
            }
        }
        PrimaryScorerKind::ExactVerdict => {
            if spec.scoring.allowed_verdicts.is_empty() {
                bail!("{label}: exact_verdict scorer requires non-empty allowed_verdicts");
            }
        }
        PrimaryScorerKind::ExternalScorer => {
            if spec.scoring.scorer_script.is_none() {
                bail!("{label}: external_scorer primary requires scoring.scorer_script");
            }
        }
        PrimaryScorerKind::AbstainCalibration
        | PrimaryScorerKind::CookOutcome
        | PrimaryScorerKind::JsonAssertions => {}
    }
    if spec.scoring.require_anchor_match {
        if spec.scoring.primary != PrimaryScorerKind::BinaryVerdict {
            bail!(
                "{label}: scoring.require_anchor_match=true is only supported on binary_verdict scorers"
            );
        }
        if !spec.has_diagnostic(DiagnosticKind::Anchors) {
            bail!(
                "{label}: scoring.require_anchor_match=true requires `anchors` in scoring.diagnostics"
            );
        }
    }
    if spec.has_diagnostic(DiagnosticKind::ExternalScorer) && spec.scoring.scorer_script.is_none() {
        bail!("{label}: external_scorer diagnostic requires scoring.scorer_script");
    }
    Ok(())
}

fn hash_spec_and_scripts(raw_toml: &str, spec: &EvalTypeSpec) -> Result<String> {
    let mut hasher = Sha256::new();
    hasher.update(format!("SPEC:{}:{}\n", spec.id, raw_toml.len()).as_bytes());
    hasher.update(raw_toml.as_bytes());
    hasher.update(b"\n");
    if let Some(script) = spec.resolve_script_runner()? {
        let bytes = fs::read(&script)
            .with_context(|| format!("read runner script {}", script.display()))?;
        hasher.update(format!("RUNNER:{}\n", bytes.len()).as_bytes());
        hasher.update(&bytes);
        hasher.update(b"\n");
    }
    if let Some(script) = spec.resolve_scorer_script()? {
        let bytes = fs::read(&script)
            .with_context(|| format!("read scorer script {}", script.display()))?;
        hasher.update(format!("SCORER:{}\n", bytes.len()).as_bytes());
        hasher.update(&bytes);
        hasher.update(b"\n");
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Registry of built-in and optional custom `eval_types/*.toml` specs + SHA-256 digests.
#[derive(Debug, Clone)]
pub struct EvalTypeRegistry {
    specs: BTreeMap<EvalTypeId, EvalTypeSpec>,
    digests: BTreeMap<EvalTypeId, String>,
}

impl EvalTypeRegistry {
    pub fn load_builtin() -> Result<Self> {
        Self::load_with_overrides(None)
    }

    pub fn load_with_overrides(extra_dir: Option<&Path>) -> Result<Self> {
        let mut specs = BTreeMap::new();
        let mut digests = BTreeMap::new();

        for (expected_id, raw) in BUILTIN_EVAL_TYPES {
            let spec: EvalTypeSpec = toml::from_str(raw)
                .with_context(|| format!("failed parsing built-in eval_type `{expected_id}`"))?;
            if spec.id.as_str() != *expected_id {
                bail!(
                    "built-in eval_type id mismatch: file `{expected_id}.toml` declared `{}`",
                    spec.id
                );
            }
            validate_spec(&spec, expected_id)?;
            let digest = hash_spec_and_scripts(raw, &spec)?;
            digests.insert(spec.id.clone(), digest);
            specs.insert(spec.id.clone(), spec);
        }

        if let Some(dir) = extra_dir {
            if !dir.is_dir() {
                bail!("eval_types directory not found: {}", dir.display());
            }
            let abs_dir =
                fs::canonicalize(dir).with_context(|| format!("canonicalize {}", dir.display()))?;
            let mut files: Vec<PathBuf> = fs::read_dir(&abs_dir)
                .with_context(|| format!("read_dir {}", abs_dir.display()))?
                .filter_map(|e| e.ok().map(|x| x.path()))
                .filter(|p| {
                    p.is_file()
                        && p.extension()
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
                })
                .collect();
            files.sort();
            for path in files {
                let raw = fs::read_to_string(&path)
                    .with_context(|| format!("read {}", path.display()))?;
                let mut spec: EvalTypeSpec =
                    toml::from_str(&raw).with_context(|| format!("parse {}", path.display()))?;
                let stem = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or_default();
                if spec.id.as_str() != stem {
                    bail!(
                        "{}: eval_type id `{}` must match filename stem `{stem}`",
                        path.display(),
                        spec.id
                    );
                }
                spec.source_dir = Some(abs_dir.clone());
                validate_spec(&spec, &path.display().to_string())?;
                let digest = hash_spec_and_scripts(&raw, &spec)?;
                digests.insert(spec.id.clone(), digest);
                specs.insert(spec.id.clone(), spec);
            }
        }

        Ok(Self { specs, digests })
    }

    pub fn get(&self, id: &EvalTypeId) -> Result<&EvalTypeSpec> {
        self.specs.get(id).ok_or_else(|| {
            anyhow!("unknown eval_type `{id}` (not in built-in or --eval-types-dir)")
        })
    }

    #[must_use]
    pub fn contains(&self, id: &EvalTypeId) -> bool {
        self.specs.contains_key(id)
    }

    #[must_use]
    pub fn digests(&self) -> &BTreeMap<EvalTypeId, String> {
        &self.digests
    }

    #[must_use]
    pub fn digests_for(&self, used: &BTreeSet<EvalTypeId>) -> BTreeMap<EvalTypeId, String> {
        let mut out = BTreeMap::new();
        for id in used {
            if let Some(d) = self.digests.get(id) {
                out.insert(id.clone(), d.clone());
            }
        }
        out
    }

    #[must_use]
    pub fn ids(&self) -> Vec<EvalTypeId> {
        self.specs.keys().cloned().collect()
    }
}

/// Variables available for strict argv placeholder rendering (zero shell interpolation).
#[derive(Debug, Clone, Default)]
pub struct TemplateVars {
    pub ws: String,
    pub item_id: String,
    pub thread: Option<String>,
    pub claim: Option<String>,
    pub against: Option<String>,
    pub against_excerpt: bool,
    pub slug: Option<String>,
    pub slot: Option<String>,
    pub path: Option<String>,
    pub extra: BTreeMap<String, String>,
    pub cook_mode: Option<String>,
    pub max_steps: Option<usize>,
    pub driver: Option<String>,
    pub referee_driver: Option<String>,
    pub model: Option<String>,
    pub referee_model: Option<String>,
    pub effort: Option<String>,
    pub eval_mode: Option<String>,
    pub eval_off: bool,
    pub max_eval_rounds: Option<u32>,
    pub skip_prechecks: bool,
    pub allow_api_billing: bool,
}

impl TemplateVars {
    fn lookup(&self, key: &str) -> Option<String> {
        if let Some(extra_key) = key.strip_prefix("target.extra.") {
            return self.extra.get(extra_key).cloned();
        }
        match key {
            "ws" => (!self.ws.is_empty()).then(|| self.ws.clone()),
            "item.id" => (!self.item_id.is_empty()).then(|| self.item_id.clone()),
            "item.cook_mode" => self.cook_mode.clone(),
            "item.max_steps" => self.max_steps.map(|n| n.to_string()),
            "target.thread" => self.thread.clone(),
            "target.claim" => self.claim.clone(),
            "target.against" => self.against.clone(),
            "target.slug" => self.slug.clone(),
            "target.slot" => self.slot.clone(),
            "target.path" => self.path.clone(),
            "run.driver" => self.driver.clone(),
            "run.referee_driver" => self.referee_driver.clone().or_else(|| self.driver.clone()),
            "run.model" => self.model.clone(),
            "run.referee_model" => self.referee_model.clone().or_else(|| self.model.clone()),
            "run.effort" => self.effort.clone(),
            "run.eval_mode" => self.eval_mode.clone(),
            "run.max_eval_rounds" => self.max_eval_rounds.map(|n| n.to_string()),
            _ => None,
        }
    }
}

/// Render a strict argv template vector with `{placeholder}` and optional `{?placeholder}` tokens.
pub fn render_argv_template(template: &[String], vars: &TemplateVars) -> Result<Vec<String>> {
    let mut out = Vec::with_capacity(template.len());
    for token in template {
        if let Some(inner) = token.strip_prefix("{?").and_then(|s| s.strip_suffix('}')) {
            if let Some(val) = vars.lookup(inner) {
                out.push(val);
            }
            continue;
        }
        let mut rendered = String::with_capacity(token.len());
        let mut rest = token.as_str();
        while let Some(open) = rest.find('{') {
            rendered.push_str(&rest[..open]);
            let after_open = &rest[open + 1..];
            let Some(close) = after_open.find('}') else {
                bail!("unclosed placeholder in argv template token `{token}`");
            };
            let key = &after_open[..close];
            let val = vars.lookup(key).ok_or_else(|| {
                anyhow!(
                    "item `{}`: missing required placeholder `{{{key}}}` for argv token `{token}`",
                    vars.item_id
                )
            })?;
            rendered.push_str(&val);
            rest = &after_open[close + 1..];
        }
        rendered.push_str(rest);
        out.push(rendered);
    }
    Ok(out)
}

/// Render the full invocation argv for an `EvalTypeSpec`, applying conditional flag slices cleanly.
pub fn render_invoke_argv(spec: &EvalTypeSpec, vars: &TemplateVars) -> Result<Vec<String>> {
    let inv = &spec.invoke;
    let mut argv = render_argv_template(&inv.args, vars)?;
    if vars.against_excerpt && !inv.when_against_excerpt.is_empty() {
        argv.extend(render_argv_template(&inv.when_against_excerpt, vars)?);
    } else if vars.against.is_some() && !inv.when_against_set.is_empty() {
        argv.extend(render_argv_template(&inv.when_against_set, vars)?);
    }
    if vars.model.is_some() && !inv.when_model_set.is_empty() {
        argv.extend(render_argv_template(&inv.when_model_set, vars)?);
    }
    if vars.referee_model.is_some() && !inv.when_referee_model_set.is_empty() {
        argv.extend(render_argv_template(&inv.when_referee_model_set, vars)?);
    }
    if vars.eval_off && !inv.when_eval_off.is_empty() {
        argv.extend(render_argv_template(&inv.when_eval_off, vars)?);
    }
    if vars.skip_prechecks && !inv.when_skip_prechecks.is_empty() {
        argv.extend(render_argv_template(&inv.when_skip_prechecks, vars)?);
    }
    if vars.max_steps.is_some() && !inv.when_max_steps_set.is_empty() {
        argv.extend(render_argv_template(&inv.when_max_steps_set, vars)?);
    }
    if vars.allow_api_billing && !inv.when_allow_api_billing.is_empty() {
        argv.extend(render_argv_template(&inv.when_allow_api_billing, vars)?);
    }
    Ok(argv)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_eval_types_load_and_render_strictly() {
        let reg = EvalTypeRegistry::load_builtin().unwrap();
        assert_eq!(reg.ids().len(), 9);
        for name in [
            "card_referee",
            "card_referee_anchored",
            "card_fidelity",
            "slot_fidelity",
            "slot_proof",
            "seam_audit",
            "triage_s1",
            "cook_pilot",
            "cook_l3",
        ] {
            let id = EvalTypeId::parse(name).unwrap();
            assert!(reg.contains(&id), "missing built-in {name}");
            assert!(reg.digests().contains_key(&id));
        }

        let spec = reg
            .get(&EvalTypeId::parse("card_referee").unwrap())
            .unwrap();
        let vars = TemplateVars {
            ws: "/tmp/ws".to_owned(),
            item_id: "demo-01".to_owned(),
            thread: Some("main".to_owned()),
            claim: Some("c1".to_owned()),
            driver: Some("mock-ref".to_owned()),
            effort: Some("high".to_owned()),
            model: Some("opus".to_owned()),
            eval_off: true,
            ..TemplateVars::default()
        };
        let argv = render_invoke_argv(spec, &vars).unwrap();
        assert_eq!(
            argv,
            vec![
                "--root",
                "/tmp/ws",
                "referee",
                "run",
                "main",
                "c1",
                "--driver",
                "mock-ref",
                "--effort",
                "high",
                "--json",
                "--model",
                "opus",
                "--no-eval",
            ]
        );
    }

    #[test]
    fn eval_type_id_rejects_traversal_and_uppercase() {
        assert!(EvalTypeId::parse("../evil").is_err());
        assert!(EvalTypeId::parse("CardReferee").is_err());
        assert!(EvalTypeId::parse("").is_err());
        assert!(EvalTypeId::parse("custom_eval-2").is_ok());
    }

    #[test]
    fn custom_eval_type_override_and_script_confinement() {
        let tmp = tempfile::tempdir().unwrap();
        let scorer = tmp.path().join("score_custom.py");
        fs::write(&scorer, "print('{\"primary_correct\": true}')\n").unwrap();
        fs::write(
            tmp.path().join("custom_check.toml"),
            r#"
schema_version = 1
id = "custom_check"
description = "Custom config-only evaluation"

[invoke]
runner = "autocrank"
args = ["--root", "{ws}", "check", "--json"]

[scoring]
primary = "external_scorer"
scorer_script = "score_custom.py"
"#,
        )
        .unwrap();

        let reg = EvalTypeRegistry::load_with_overrides(Some(tmp.path())).unwrap();
        let custom_id = EvalTypeId::parse("custom_check").unwrap();
        let spec = reg.get(&custom_id).unwrap();
        assert!(spec.uses_external_scorer());
        assert!(spec.resolve_scorer_script().unwrap().is_some());

        // Path traversal in scorer_script must be rejected on load.
        let bad_dir = tempfile::tempdir().unwrap();
        fs::write(
            bad_dir.path().join("escape_eval.toml"),
            r#"
schema_version = 1
id = "escape_eval"

[invoke]
args = ["--root", "{ws}", "check"]

[scoring]
primary = "external_scorer"
scorer_script = "../escape.py"
"#,
        )
        .unwrap();
        assert!(EvalTypeRegistry::load_with_overrides(Some(bad_dir.path())).is_err());
    }
}
