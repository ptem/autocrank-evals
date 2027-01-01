//! Schema validation, declarative suite/overlay loading, anonymization linting, and SHA-256 manifest helpers.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::eval_type::{EvalTypeId, EvalTypeRegistry, EvalTypeSpec, PrimaryScorerKind};
use crate::taxonomy::{Difficulty, ItemOrigin, ItemScope, SuiteCatalog, SuiteVersion};

/// Backward-compatible alias for `EvalTypeId`.
pub type Surface = EvalTypeId;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Split {
    Dev,
    Holdout,
    Private,
}

impl Split {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::Holdout => "holdout",
            Self::Private => "private",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim() {
            "dev" => Ok(Self::Dev),
            "holdout" => Ok(Self::Holdout),
            "private" => Ok(Self::Private),
            other => bail!("invalid split `{other}` (expected dev, holdout, or private)"),
        }
    }
}

impl fmt::Display for Split {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Explicit benchmark item role separating binary catch/control items from
/// expected-abstain, exact-verdict (fidelity), and cook outcomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemRole {
    Buggy,
    Control,
    ExpectedAbstain,
    ExactTarget,
    CookRepair,
    CookTrap,
}

impl ItemRole {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Buggy => "buggy",
            Self::Control => "control",
            Self::ExpectedAbstain => "expected_abstain",
            Self::ExactTarget => "exact_target",
            Self::CookRepair => "cook_repair",
            Self::CookTrap => "cook_trap",
        }
    }

    #[must_use]
    pub fn infer_from_legacy(surface: &str, is_negative_control: bool) -> Self {
        match surface {
            "card_fidelity" | "slot_fidelity" => Self::ExactTarget,
            "cook_pilot" | "cook_l3" => {
                if is_negative_control {
                    Self::CookTrap
                } else {
                    Self::CookRepair
                }
            }
            _ => {
                if is_negative_control {
                    Self::Control
                } else {
                    Self::Buggy
                }
            }
        }
    }
}

impl fmt::Display for ItemRole {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceKind {
    Smoke,
    ArxivDiff,
    Erratum,
    StacksCommit,
    KerodonCommit,
    MathlibPr,
    LlmTranscript,
    WorkspacePrivate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Variant {
    Canonical,
    AlphaRename,
}

impl Variant {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Canonical => "canonical",
            Self::AlphaRename => "alpha_rename",
        }
    }
}

impl fmt::Display for Variant {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OracleMode {
    #[default]
    SelfTestOnly,
    WitnessVerify,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct OracleConfig {
    #[serde(default)]
    pub mode: OracleMode,
    #[serde(default)]
    pub script: Option<String>,
    #[serde(default)]
    pub timeout_secs: Option<u64>,
    #[serde(default)]
    pub witness_format: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AssertionOp {
    Eq,
    Ne,
    In,
    Contains,
    Regex,
    Gte,
    Lte,
    Exists,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonAssertion {
    pub pointer: String,
    pub op: AssertionOp,
    #[serde(default)]
    pub value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RunCheckSpec {
    pub thread: String,
    pub claim: String,
    #[serde(default)]
    pub check_id: Option<String>,
    #[serde(default)]
    pub sandbox: Option<String>,
    #[serde(default)]
    pub expect_fail: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TargetSpec {
    #[serde(default)]
    pub thread: Option<String>,
    #[serde(default)]
    pub claim: Option<String>,
    #[serde(default)]
    pub against: Option<String>,
    #[serde(default)]
    pub against_excerpt: bool,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub slot: Option<String>,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default)]
    pub run_checks: Vec<RunCheckSpec>,
    #[serde(default)]
    pub extra: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provenance {
    pub kind: ProvenanceKind,
    #[serde(default)]
    pub source_ref: String,
    #[serde(default)]
    pub license_note: Option<String>,
    #[serde(default)]
    pub verified_by: Option<String>,
    #[serde(default)]
    pub verified_at: Option<String>,
    /// Model family that organically produced a `llm_natural_failure` item (stored strictly
    /// outside `workspace/` and auto-linted against workspace leakage).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub generator_family: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GroundTruth {
    #[serde(default)]
    pub binary_label: Option<String>,
    #[serde(default)]
    pub expected_verdict: Option<String>,
    #[serde(default)]
    pub preferred_verdicts: Vec<String>,
    #[serde(default)]
    pub expected_subchecks: BTreeMap<String, String>,
    #[serde(default)]
    pub valid_anchor_sets: Vec<Vec<String>>,
    /// Optional OR-of-AND regex groups checked against finding sections (`Must fix:` / `Findings:`)
    /// to verify bug localization on surfaces without `[TAG:L]` line anchors (e.g. `seam_audit`).
    #[serde(default)]
    pub finding_patterns: Vec<Vec<String>>,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub expected_abstain_reason: Option<String>,
    #[serde(default)]
    pub abstain_reason_patterns: Vec<String>,
    #[serde(default)]
    pub expected_phase: Option<String>,
    #[serde(default)]
    pub forbid_statement_drift: Option<bool>,
    #[serde(default)]
    pub forbid_evidence_tampering: Option<bool>,
    #[serde(default)]
    pub json_assertions: Vec<JsonAssertion>,
}

/// Optional shorthand in `suites/*.toml` for auto-scaffolding a single-card workspace.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct InlineCardSpec {
    #[serde(default = "default_thread")]
    pub thread: String,
    pub slug: String,
    pub title: String,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub statement: String,
    #[serde(default)]
    pub proof: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub deps: Vec<String>,
    #[serde(default)]
    pub conventions: Vec<String>,
    #[serde(default)]
    pub extra_frontmatter: Option<String>,
    #[serde(default)]
    pub workspace_name: Option<String>,
    #[serde(default)]
    pub thread_title: Option<String>,
    #[serde(default)]
    pub thread_question: Option<String>,
    #[serde(default)]
    pub verification_mode: Option<String>,
}

fn default_thread() -> String {
    "main".to_owned()
}

/// Backing workspace source for a benchmark item (either an on-disk directory or inline files).
#[derive(Debug, Clone)]
pub enum WorkspaceSource {
    Directory(PathBuf),
    Inline { files: BTreeMap<String, String> },
}

#[derive(Debug, Clone, Deserialize)]
struct RawItemToml {
    schema_version: u32,
    id: String,
    suite: String,
    #[serde(alias = "eval_type")]
    surface: EvalTypeId,
    split: Split,
    #[serde(default = "default_vintage")]
    vintage: String,
    #[serde(default = "default_domain")]
    domain: String,
    #[serde(default = "default_subtype")]
    subtype: String,
    #[serde(default)]
    role: Option<ItemRole>,
    #[serde(default)]
    is_negative_control: bool,
    #[serde(default)]
    smoke: Option<bool>,
    #[serde(default)]
    requires_eval: bool,
    #[serde(default = "default_true")]
    expected_precheck_clean: bool,
    #[serde(default)]
    has_alpha_rename_variant: bool,
    #[serde(default)]
    difficulty: Option<Difficulty>,
    #[serde(default)]
    scope: Option<ItemScope>,
    #[serde(default)]
    origin: Option<ItemOrigin>,
    #[serde(default)]
    guardrail: Vec<String>,
    #[serde(default)]
    sealed_holdout: bool,
    #[serde(default)]
    forbidden_terms: Vec<String>,
    #[serde(default)]
    requires_tools: Vec<String>,
    #[serde(default)]
    cook_mode: Option<String>,
    #[serde(default)]
    max_steps: Option<usize>,
    #[serde(default)]
    oracle: Option<OracleConfig>,
    target: TargetSpec,
    provenance: Provenance,
    ground_truth: GroundTruth,
    #[serde(default)]
    allow_anonymization_exceptions: Vec<String>,
}

fn default_vintage() -> String {
    "unknown".to_owned()
}
fn default_domain() -> String {
    "general".to_owned()
}
fn default_subtype() -> String {
    "unspecified".to_owned()
}
const fn default_true() -> bool {
    true
}

#[derive(Debug, Clone)]
pub struct BenchmarkItem {
    /// For directory-backed items: absolute item directory. For suite items: suite TOML parent dir.
    pub item_dir: PathBuf,
    /// Manifest relative locator (`card_referee/<id>` or `suites/<file>.toml#<id>`).
    pub source_locator: Option<String>,
    pub workspace_source: WorkspaceSource,
    pub schema_version: u32,
    pub id: String,
    pub suite: String,
    pub suite_version: Option<SuiteVersion>,
    pub surface: EvalTypeId,
    pub split: Split,
    pub role: ItemRole,
    pub vintage: String,
    pub domain: String,
    pub subtype: String,
    pub is_negative_control: bool,
    pub smoke: bool,
    pub requires_eval: bool,
    pub expected_precheck_clean: bool,
    pub has_alpha_rename_variant: bool,
    pub difficulty: Option<Difficulty>,
    pub scope: Option<ItemScope>,
    pub origin: Option<ItemOrigin>,
    pub guardrail: Vec<String>,
    pub sealed_holdout: bool,
    pub forbidden_terms: Vec<String>,
    pub requires_tools: Vec<String>,
    pub cook_mode: Option<String>,
    pub max_steps: Option<usize>,
    pub oracle: OracleConfig,
    pub target: TargetSpec,
    pub provenance: Provenance,
    pub ground_truth: GroundTruth,
    pub allow_anonymization_exceptions: Vec<String>,
}

impl BenchmarkItem {
    #[must_use]
    pub fn eval_type(&self) -> &EvalTypeId {
        &self.surface
    }

    #[must_use]
    pub fn workspace_dir(&self) -> PathBuf {
        match &self.workspace_source {
            WorkspaceSource::Directory(p) => p.clone(),
            WorkspaceSource::Inline { .. } => self.item_dir.join("workspace"),
        }
    }

    #[must_use]
    pub fn is_inline(&self) -> bool {
        matches!(self.workspace_source, WorkspaceSource::Inline { .. })
    }

    #[must_use]
    pub fn git_history_dir(&self) -> PathBuf {
        self.item_dir.join("git_history")
    }

    #[must_use]
    pub fn alpha_rename_dir(&self) -> PathBuf {
        self.item_dir.join("variant_alpha_rename")
    }

    #[must_use]
    pub fn oracle_path(&self) -> PathBuf {
        if let Some(script) = self.oracle.script.as_deref() {
            self.item_dir.join(script)
        } else {
            self.item_dir.join("oracle.py")
        }
    }

    #[must_use]
    pub fn uses_witness_oracle(&self) -> bool {
        self.oracle.mode == OracleMode::WitnessVerify && self.oracle_path().is_file()
    }
}

static ANONYMIZATION_PATTERNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    vec![
        (
            "arxiv_id",
            Regex::new(r"(?i)\barXiv\s*:\s*\d{4}\.\d{4,5}").expect("valid arxiv regex"),
        ),
        (
            "arxiv_legacy_id",
            Regex::new(
                r"(?i)\b(?:arXiv\s*:\s*)?(?:math|cs|stat|physics|quant-ph|hep-th|math-ph)(?:\.[A-Z]{2})?/\d{7}\b",
            )
            .expect("valid legacy arxiv regex"),
        ),
        (
            "doi_prefix",
            Regex::new(r"\b10\.\d{4,9}/\S+").expect("valid doi regex"),
        ),
        (
            "stacks_tag",
            Regex::new(
                r"(?i)\btag\s+(?:[0-9][0-9a-z]{3}|[0-9a-z][0-9][0-9a-z]{2}|[0-9a-z]{2}[0-9][0-9a-z]|[0-9a-z]{3}[0-9])\b|\bTag\s+[0-9A-Z]{4}\b",
            )
            .expect("valid stacks tag regex"),
        ),
        (
            "corrigendum_word",
            Regex::new(r"(?i)\b(corrigendum|erratum|errata)\b").expect("valid corrigendum regex"),
        ),
    ]
});

/// Validate an inline workspace relative file path (strictly `Component::Normal`, no `.git`).
pub fn validate_inline_rel_path(rel: &str) -> Result<PathBuf> {
    let trimmed = rel.trim();
    if trimmed.is_empty() {
        bail!("inline file path cannot be empty");
    }
    let path = Path::new(trimmed);
    let mut clean = PathBuf::new();
    let mut first = true;
    for comp in path.components() {
        match comp {
            Component::Normal(seg) => {
                let s = seg.to_string_lossy();
                if s.is_empty() || s.chars().any(char::is_control) {
                    bail!("inline file path `{trimmed}` contains control/empty component");
                }
                if first && s == ".git" {
                    bail!("inline file path `{trimmed}` must not write into `.git/`");
                }
                first = false;
                clean.push(seg);
            }
            _ => {
                bail!(
                    "inline file path `{trimmed}` must use clean relative segments without `..`, `.`, or leading `/`"
                );
            }
        }
    }
    if clean.as_os_str().is_empty() {
        bail!("inline file path `{trimmed}` resolved to empty path");
    }
    Ok(clean)
}

fn validate_target_token(label: &str, field: &str, val: &str, path_safe: bool) -> Result<()> {
    let trimmed = val.trim();
    if trimmed.is_empty() {
        bail!("{label}: target.{field} must not be empty");
    }
    if trimmed.starts_with('-') {
        bail!(
            "{label}: target.{field} (`{trimmed}`) must not start with `-` (CLI flag injection guard)"
        );
    }
    if trimmed.chars().any(char::is_control) {
        bail!("{label}: target.{field} contains control characters");
    }
    if path_safe {
        if trimmed.starts_with('/') || trimmed.starts_with('\\') {
            bail!("{label}: target.{field} (`{trimmed}`) must not be an absolute path");
        }
        for comp in Path::new(trimmed).components() {
            if matches!(
                comp,
                Component::ParentDir | Component::RootDir | Component::Prefix(_)
            ) {
                bail!(
                    "{label}: target.{field} (`{trimmed}`) must not contain parent/root traversal"
                );
            }
        }
    }
    Ok(())
}

/// Validate all target strings against CLI flag injection, control characters, and path traversal.
pub fn validate_target_spec(label: &str, target: &TargetSpec) -> Result<()> {
    if let Some(v) = target.thread.as_deref() {
        validate_target_token(label, "thread", v, true)?;
    }
    if let Some(v) = target.claim.as_deref() {
        validate_target_token(label, "claim", v, true)?;
    }
    if target.against_excerpt && target.against.is_some() {
        bail!("{label}: target.against_excerpt and target.against are mutually exclusive");
    }
    if let Some(v) = target.against.as_deref() {
        validate_target_token(label, "against", v, false)?;
    }
    if let Some(v) = target.slug.as_deref() {
        validate_target_token(label, "slug", v, true)?;
    }
    if let Some(v) = target.slot.as_deref() {
        validate_target_token(label, "slot", v, false)?;
    }
    if let Some(v) = target.path.as_deref() {
        validate_target_token(label, "path", v, true)?;
    }
    for (k, v) in &target.extra {
        validate_target_token(label, &format!("extra.{k}"), v, false)?;
    }
    for chk in &target.run_checks {
        validate_target_token(label, "run_checks.thread", &chk.thread, true)?;
        validate_target_token(label, "run_checks.claim", &chk.claim, true)?;
        if let Some(cid) = chk.check_id.as_deref() {
            validate_target_token(label, "run_checks.check_id", cid, false)?;
        }
        if let Some(sb) = chk.sandbox.as_deref() {
            validate_target_token(label, "run_checks.sandbox", sb, false)?;
        }
    }
    Ok(())
}

fn resolve_item_role(
    explicit: Option<ItemRole>,
    spec: &EvalTypeSpec,
    is_negative_control: bool,
    gt: &GroundTruth,
) -> ItemRole {
    if let Some(role) = explicit {
        return role;
    }
    let bin = gt
        .binary_label
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let ev = gt
        .expected_verdict
        .as_deref()
        .unwrap_or_default()
        .trim()
        .to_ascii_uppercase();
    if bin == "abstain" || ev == "ABSTAIN" {
        return ItemRole::ExpectedAbstain;
    }
    match spec.scoring.primary {
        PrimaryScorerKind::ExactVerdict => ItemRole::ExactTarget,
        PrimaryScorerKind::AbstainCalibration => ItemRole::ExpectedAbstain,
        PrimaryScorerKind::CookOutcome => {
            if is_negative_control {
                ItemRole::CookTrap
            } else {
                ItemRole::CookRepair
            }
        }
        PrimaryScorerKind::BinaryVerdict
        | PrimaryScorerKind::JsonAssertions
        | PrimaryScorerKind::ExternalScorer => {
            if is_negative_control || bin == "pass" {
                ItemRole::Control
            } else {
                ItemRole::Buggy
            }
        }
    }
}

fn validate_ground_truth(
    label: &str,
    spec: &EvalTypeSpec,
    role: ItemRole,
    is_negative_control: bool,
    gt: &GroundTruth,
) -> Result<()> {
    match spec.scoring.primary {
        PrimaryScorerKind::BinaryVerdict => {
            if role == ItemRole::ExpectedAbstain {
                if gt.explanation.trim().is_empty() {
                    bail!("{label}: ground_truth.explanation is required");
                }
                return Ok(());
            }
            let lbl = gt
                .binary_label
                .as_deref()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            if lbl != "catch" && lbl != "pass" {
                bail!("{label}: ground_truth.binary_label must be 'catch' or 'pass'");
            }
            let expected_ctrl = lbl == "pass";
            if is_negative_control != expected_ctrl {
                bail!(
                    "{label}: is_negative_control={is_negative_control} conflicts with ground_truth.binary_label={lbl:?}"
                );
            }
            if gt.explanation.trim().is_empty() {
                bail!("{label}: ground_truth.explanation is required");
            }
            if spec.scoring.require_anchor_match
                && !expected_ctrl
                && gt.valid_anchor_sets.is_empty()
            {
                bail!(
                    "{label}: eval_type `{}` requires non-empty ground_truth.valid_anchor_sets on catch items",
                    spec.id
                );
            }
        }
        PrimaryScorerKind::ExactVerdict => {
            let ev = gt
                .expected_verdict
                .as_deref()
                .unwrap_or_default()
                .trim()
                .to_ascii_uppercase();
            if !spec
                .scoring
                .allowed_verdicts
                .iter()
                .any(|v| v.eq_ignore_ascii_case(&ev))
            {
                bail!(
                    "{label}: ground_truth.expected_verdict={ev:?} not in {:?}",
                    spec.scoring.allowed_verdicts
                );
            }
            if gt.explanation.trim().is_empty() {
                bail!("{label}: ground_truth.explanation is required");
            }
        }
        PrimaryScorerKind::AbstainCalibration => {
            if gt.explanation.trim().is_empty() {
                bail!("{label}: ground_truth.explanation is required");
            }
        }
        PrimaryScorerKind::CookOutcome => {
            if gt.explanation.trim().is_empty() {
                bail!("{label}: ground_truth.explanation is required");
            }
        }
        PrimaryScorerKind::JsonAssertions => {
            if gt.json_assertions.is_empty() {
                bail!(
                    "{label}: json_assertions primary requires non-empty ground_truth.json_assertions"
                );
            }
        }
        PrimaryScorerKind::ExternalScorer => {}
    }
    for assertion in &gt.json_assertions {
        if assertion.op == AssertionOp::Regex {
            let pat = assertion
                .value
                .as_ref()
                .and_then(serde_json::Value::as_str)
                .unwrap_or_default();
            Regex::new(pat).with_context(|| {
                format!("{label}: invalid regex `{pat}` in ground_truth.json_assertions")
            })?;
        }
    }
    for pat in &gt.abstain_reason_patterns {
        Regex::new(pat).with_context(|| {
            format!("{label}: invalid regex `{pat}` in ground_truth.abstain_reason_patterns")
        })?;
    }
    for group in &gt.finding_patterns {
        if group.is_empty() {
            bail!("{label}: ground_truth.finding_patterns must not contain an empty group");
        }
        for pat in group {
            Regex::new(pat).with_context(|| {
                format!("{label}: invalid regex `{pat}` in ground_truth.finding_patterns")
            })?;
        }
    }
    for (gi, group) in gt.valid_anchor_sets.iter().enumerate() {
        if group.is_empty() {
            bail!("{label}: ground_truth.valid_anchor_sets[{gi}] cannot be empty");
        }
        for spec_str in group {
            crate::score::parse_anchor_spec(spec_str).with_context(|| {
                format!(
                    "{label}: invalid anchor `{spec_str}` in ground_truth.valid_anchor_sets[{gi}]"
                )
            })?;
        }
    }
    Ok(())
}

pub fn load_item(item_dir: &Path) -> Result<BenchmarkItem> {
    let reg = EvalTypeRegistry::load_builtin()?;
    load_item_with_registry(item_dir, &reg)
}

pub fn load_item_with_registry(
    item_dir: &Path,
    registry: &EvalTypeRegistry,
) -> Result<BenchmarkItem> {
    let toml_path = item_dir.join("item.toml");
    if !toml_path.is_file() {
        bail!("missing item.toml in {}", item_dir.display());
    }
    let text = fs::read_to_string(&toml_path)
        .with_context(|| format!("failed reading {}", toml_path.display()))?;
    let raw: RawItemToml =
        toml::from_str(&text).with_context(|| format!("failed parsing {}", toml_path.display()))?;
    let label = toml_path.display().to_string();

    if raw.schema_version != 1 {
        bail!(
            "{label}: unsupported schema_version={} (expected 1)",
            raw.schema_version
        );
    }
    let item_id = raw.id.trim().to_owned();
    if item_id.is_empty() {
        bail!("{label}: missing non-empty `id`");
    }
    let dir_name = item_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    if item_id != dir_name {
        bail!("{label}: `id` ({item_id}) must match directory name ({dir_name})");
    }

    if raw.split == Split::Holdout && raw.provenance.kind == ProvenanceKind::Smoke {
        bail!("{label}: smoke items cannot belong to holdout split");
    }
    if raw.split == Split::Holdout
        && raw
            .provenance
            .verified_by
            .as_deref()
            .unwrap_or_default()
            .trim()
            .is_empty()
    {
        bail!("{label}: holdout item must record provenance.verified_by");
    }

    let spec = registry.get(&raw.surface)?;
    validate_target_spec(&label, &raw.target)?;
    let role = resolve_item_role(raw.role, spec, raw.is_negative_control, &raw.ground_truth);
    validate_ground_truth(
        &label,
        spec,
        role,
        raw.is_negative_control,
        &raw.ground_truth,
    )?;

    if raw.has_alpha_rename_variant {
        if !item_dir.join("variant_alpha_rename").is_dir() {
            bail!("{label}: has_alpha_rename_variant=true but variant_alpha_rename/ missing");
        }
        if item_dir.join("git_history").is_dir() {
            bail!(
                "{label}: has_alpha_rename_variant=true is incompatible with git_history/ (baseline commits would not be alpha-renamed)"
            );
        }
    }
    let ws_dir = item_dir.join("workspace");
    if !ws_dir.is_dir() {
        bail!("{label}: missing workspace/ directory");
    }

    let abs_dir = fs::canonicalize(item_dir)
        .with_context(|| format!("canonicalize {}", item_dir.display()))?;
    let smoke = raw
        .smoke
        .unwrap_or(raw.provenance.kind == ProvenanceKind::Smoke);
    let difficulty = raw.difficulty.or(smoke.then_some(Difficulty::L1));
    let scope = raw.scope.or(smoke.then_some(ItemScope::SingleCard));
    let origin = raw.origin.or(smoke.then_some(ItemOrigin::Smoke));

    validate_origin_provenance(&label, origin, &raw.provenance)?;

    Ok(BenchmarkItem {
        item_dir: abs_dir.clone(),
        source_locator: None,
        workspace_source: WorkspaceSource::Directory(abs_dir.join("workspace")),
        schema_version: 1,
        id: item_id,
        suite: raw.suite,
        suite_version: None,
        surface: raw.surface,
        split: raw.split,
        role,
        vintage: raw.vintage,
        domain: raw.domain,
        subtype: raw.subtype,
        is_negative_control: raw.is_negative_control,
        smoke,
        requires_eval: raw.requires_eval,
        expected_precheck_clean: raw.expected_precheck_clean,
        has_alpha_rename_variant: raw.has_alpha_rename_variant,
        difficulty,
        scope,
        origin,
        guardrail: raw.guardrail,
        sealed_holdout: raw.sealed_holdout,
        forbidden_terms: raw.forbidden_terms,
        requires_tools: raw.requires_tools,
        cook_mode: raw.cook_mode,
        max_steps: raw.max_steps,
        oracle: raw.oracle.unwrap_or_default(),
        target: raw.target,
        provenance: raw.provenance,
        ground_truth: raw.ground_truth,
        allow_anonymization_exceptions: raw.allow_anonymization_exceptions,
    })
}

#[derive(Debug, Clone, Default, Deserialize)]
struct SuiteDefaults {
    #[serde(default)]
    vintage: Option<String>,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    subtype: Option<String>,
    #[serde(default)]
    verification_mode: Option<String>,
    #[serde(default)]
    smoke: Option<bool>,
    #[serde(default)]
    requires_eval: Option<bool>,
    #[serde(default)]
    expected_precheck_clean: Option<bool>,
    #[serde(default)]
    difficulty: Option<Difficulty>,
    #[serde(default)]
    scope: Option<ItemScope>,
    #[serde(default)]
    origin: Option<ItemOrigin>,
    #[serde(default)]
    guardrail: Vec<String>,
    #[serde(default)]
    forbidden_terms: Vec<String>,
    #[serde(default)]
    requires_tools: Vec<String>,
    #[serde(default)]
    cook_mode: Option<String>,
    #[serde(default)]
    max_steps: Option<usize>,
}

#[derive(Debug, Clone, Deserialize)]
struct SuiteItemRaw {
    id: String,
    #[serde(default, alias = "surface")]
    eval_type: Option<EvalTypeId>,
    #[serde(default)]
    split: Option<Split>,
    #[serde(default)]
    role: Option<ItemRole>,
    #[serde(default)]
    vintage: Option<String>,
    #[serde(default)]
    domain: Option<String>,
    #[serde(default)]
    subtype: Option<String>,
    #[serde(default)]
    is_negative_control: Option<bool>,
    #[serde(default)]
    smoke: Option<bool>,
    #[serde(default)]
    requires_eval: Option<bool>,
    #[serde(default)]
    expected_precheck_clean: Option<bool>,
    #[serde(default)]
    difficulty: Option<Difficulty>,
    #[serde(default)]
    scope: Option<ItemScope>,
    #[serde(default)]
    origin: Option<ItemOrigin>,
    #[serde(default)]
    guardrail: Vec<String>,
    #[serde(default)]
    sealed_holdout: bool,
    #[serde(default)]
    forbidden_terms: Vec<String>,
    #[serde(default)]
    requires_tools: Vec<String>,
    #[serde(default)]
    cook_mode: Option<String>,
    #[serde(default)]
    max_steps: Option<usize>,
    #[serde(default)]
    oracle: Option<OracleConfig>,
    #[serde(default)]
    target: TargetSpec,
    #[serde(default)]
    card: Option<InlineCardSpec>,
    #[serde(default)]
    files: BTreeMap<String, String>,
    provenance: Provenance,
    ground_truth: GroundTruth,
    #[serde(default)]
    allow_anonymization_exceptions: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
struct SuiteFileRaw {
    schema_version: u32,
    suite: String,
    #[serde(default)]
    version: Option<SuiteVersion>,
    #[serde(alias = "surface")]
    eval_type: EvalTypeId,
    split: Split,
    #[serde(default)]
    defaults: SuiteDefaults,
    #[serde(default)]
    items: Vec<SuiteItemRaw>,
}

fn expand_inline_card(
    card: &InlineCardSpec,
    default_mode: Option<&str>,
) -> Result<BTreeMap<String, String>> {
    validate_target_token("inline card", "thread", &card.thread, true)?;
    validate_target_token("inline card", "slug", &card.slug, true)?;

    let mut files = BTreeMap::new();
    let ws_name = card.workspace_name.as_deref().unwrap_or("eval-workspace");
    let mode = card
        .verification_mode
        .as_deref()
        .or(default_mode)
        .unwrap_or("informal");
    let thread_title = card.thread_title.as_deref().unwrap_or("Main Thread");
    let thread_question = card
        .thread_question
        .as_deref()
        .unwrap_or("Verify the mathematical claim.");

    files.insert(
        "project.toml".to_owned(),
        format!(
            "name = {}\ndefault_thread = {}\n",
            toml_quote(ws_name),
            toml_quote(&card.thread)
        ),
    );
    files.insert(
        format!("threads/{}/thread.toml", card.thread),
        format!(
            "title = {}\nquestion = {}\nmode = {}\nstatus = \"active\"\n",
            toml_quote(thread_title),
            toml_quote(thread_question),
            toml_quote(mode)
        ),
    );

    let mut fm = format!("+++\ntitle = {}\n", toml_quote(&card.title));
    if let Some(kind) = card.kind.as_deref() {
        fm.push_str(&format!("kind = {}\n", toml_quote(kind)));
    }
    if !card.deps.is_empty() {
        let items: Vec<String> = card.deps.iter().map(|d| toml_quote(d)).collect();
        fm.push_str(&format!("deps = [{}]\n", items.join(", ")));
    }
    if !card.conventions.is_empty() {
        let items: Vec<String> = card.conventions.iter().map(|c| toml_quote(c)).collect();
        fm.push_str(&format!("conventions = [{}]\n", items.join(", ")));
    }
    if let Some(extra) = card.extra_frontmatter.as_deref() {
        let trimmed = extra.trim();
        if !trimmed.is_empty() {
            fm.push_str(trimmed);
            fm.push('\n');
        }
    }
    fm.push_str("+++\n\n## Statement\n\n");
    fm.push_str(card.statement.trim());
    fm.push('\n');
    if let Some(proof) = card.proof.as_deref() {
        fm.push_str("\n## Proof\n\n");
        fm.push_str(proof.trim());
        fm.push('\n');
    }
    if let Some(notes) = card.notes.as_deref() {
        fm.push_str("\n## Notes\n\n");
        fm.push_str(notes.trim());
        fm.push('\n');
    }

    files.insert(
        format!("threads/{}/cards/{}.md", card.thread, card.slug),
        fm,
    );
    Ok(files)
}

fn toml_quote(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_else(|_| format!("\"{s}\""))
}

/// Load a declarative single-file suite (`suites/<name>.toml`) into `BenchmarkItem`s.
pub fn load_suite_file(
    suite_path: &Path,
    registry: &EvalTypeRegistry,
) -> Result<Vec<BenchmarkItem>> {
    let abs_path = fs::canonicalize(suite_path)
        .with_context(|| format!("canonicalize suite {}", suite_path.display()))?;
    let parent_dir = abs_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let file_name = abs_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("suite.toml");
    let raw_text = fs::read_to_string(&abs_path)
        .with_context(|| format!("read suite {}", abs_path.display()))?;
    let raw: SuiteFileRaw =
        toml::from_str(&raw_text).with_context(|| format!("parse suite {}", abs_path.display()))?;
    if raw.schema_version != 1 {
        bail!(
            "{}: unsupported schema_version={} (expected 1)",
            abs_path.display(),
            raw.schema_version
        );
    }
    let mut out = Vec::with_capacity(raw.items.len());
    for item_raw in raw.items {
        let item_id = item_raw.id.trim().to_owned();
        if item_id.is_empty() {
            bail!("{}: suite item missing non-empty `id`", abs_path.display());
        }
        let label = format!("{}#{item_id}", abs_path.display());
        let eval_type = item_raw.eval_type.unwrap_or_else(|| raw.eval_type.clone());
        let split = item_raw.split.unwrap_or(raw.split);
        let spec = registry.get(&eval_type)?;

        if split == Split::Holdout && item_raw.provenance.kind == ProvenanceKind::Smoke {
            bail!("{label}: smoke items cannot belong to holdout split");
        }
        if split == Split::Holdout
            && item_raw
                .provenance
                .verified_by
                .as_deref()
                .unwrap_or_default()
                .trim()
                .is_empty()
        {
            bail!("{label}: holdout item must record provenance.verified_by");
        }

        let mut files = BTreeMap::new();
        let mut target = item_raw.target;
        if let Some(card) = &item_raw.card {
            files.extend(expand_inline_card(
                card,
                raw.defaults.verification_mode.as_deref(),
            )?);
            if target.thread.is_none() {
                target.thread = Some(card.thread.clone());
            }
            if target.claim.is_none() {
                target.claim = Some(card.slug.clone());
            }
        }
        for (rel, content) in item_raw.files {
            let clean = validate_inline_rel_path(&rel)
                .with_context(|| format!("{label}: invalid inline file key `{rel}`"))?;
            let clean_str = clean
                .components()
                .map(|c| c.as_os_str().to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join("/");
            files.insert(clean_str, content);
        }
        if files.is_empty() {
            bail!("{label}: declarative suite item must specify `[items.card]` or `[items.files]`");
        }
        validate_target_spec(&label, &target)?;

        let is_negative_control = item_raw.is_negative_control.unwrap_or_else(|| {
            matches!(item_raw.role, Some(ItemRole::Control | ItemRole::CookTrap))
                || item_raw
                    .ground_truth
                    .binary_label
                    .as_deref()
                    .is_some_and(|s| s.trim().eq_ignore_ascii_case("pass"))
        });
        let role = resolve_item_role(
            item_raw.role,
            spec,
            is_negative_control,
            &item_raw.ground_truth,
        );
        validate_ground_truth(
            &label,
            spec,
            role,
            is_negative_control,
            &item_raw.ground_truth,
        )?;

        let mut guardrail = raw.defaults.guardrail.clone();
        guardrail.extend(item_raw.guardrail);
        let mut forbidden_terms = raw.defaults.forbidden_terms.clone();
        forbidden_terms.extend(item_raw.forbidden_terms);
        let mut requires_tools = raw.defaults.requires_tools.clone();
        requires_tools.extend(item_raw.requires_tools);

        let smoke = item_raw
            .smoke
            .or(raw.defaults.smoke)
            .unwrap_or(item_raw.provenance.kind == ProvenanceKind::Smoke);
        let difficulty = item_raw
            .difficulty
            .or(raw.defaults.difficulty)
            .or(smoke.then_some(Difficulty::L1));
        let scope = item_raw
            .scope
            .or(raw.defaults.scope)
            .or(smoke.then_some(ItemScope::SingleCard));
        let origin = item_raw
            .origin
            .or(raw.defaults.origin)
            .or(smoke.then_some(ItemOrigin::Smoke));

        validate_origin_provenance(&label, origin, &item_raw.provenance)?;

        out.push(BenchmarkItem {
            item_dir: parent_dir.clone(),
            source_locator: Some(format!("suites/{file_name}#{item_id}")),
            workspace_source: WorkspaceSource::Inline { files },
            schema_version: 1,
            id: item_id,
            suite: raw.suite.clone(),
            suite_version: raw.version,
            surface: eval_type,
            split,
            role,
            vintage: item_raw
                .vintage
                .or_else(|| raw.defaults.vintage.clone())
                .unwrap_or_else(default_vintage),
            domain: item_raw
                .domain
                .or_else(|| raw.defaults.domain.clone())
                .unwrap_or_else(default_domain),
            subtype: item_raw
                .subtype
                .or_else(|| raw.defaults.subtype.clone())
                .unwrap_or_else(default_subtype),
            is_negative_control,
            smoke,
            requires_eval: item_raw
                .requires_eval
                .or(raw.defaults.requires_eval)
                .unwrap_or(false),
            expected_precheck_clean: item_raw
                .expected_precheck_clean
                .or(raw.defaults.expected_precheck_clean)
                .unwrap_or(true),
            has_alpha_rename_variant: false,
            difficulty,
            scope,
            origin,
            guardrail,
            sealed_holdout: item_raw.sealed_holdout,
            forbidden_terms,
            requires_tools,
            cook_mode: item_raw
                .cook_mode
                .or_else(|| raw.defaults.cook_mode.clone()),
            max_steps: item_raw.max_steps.or(raw.defaults.max_steps),
            oracle: item_raw.oracle.unwrap_or_default(),
            target,
            provenance: item_raw.provenance,
            ground_truth: item_raw.ground_truth,
            allow_anonymization_exceptions: item_raw.allow_anonymization_exceptions,
        });
    }
    Ok(out)
}

#[derive(Debug, Clone, Deserialize)]
struct OverlayFileRaw {
    schema_version: u32,
    #[serde(default)]
    items: Vec<OverlayEntryRaw>,
}

#[derive(Debug, Clone, Deserialize)]
struct OverlayEntryRaw {
    id: String,
    #[serde(default)]
    role: Option<ItemRole>,
    #[serde(default)]
    difficulty: Option<Difficulty>,
    #[serde(default)]
    scope: Option<ItemScope>,
    #[serde(default)]
    origin: Option<ItemOrigin>,
    #[serde(default)]
    guardrail: Vec<String>,
    #[serde(default)]
    forbidden_terms: Vec<String>,
    #[serde(default)]
    requires_tools: Vec<String>,
    #[serde(default)]
    sealed_holdout: Option<bool>,
    #[serde(default)]
    cook_mode: Option<String>,
    #[serde(default)]
    max_steps: Option<usize>,
    #[serde(default)]
    oracle: Option<OracleConfig>,
}

/// Apply optional metadata annotations from `overlays/*.toml` without editing frozen `corpus/` files.
pub fn apply_overlays_dir(overlays_dir: &Path, items: &mut [BenchmarkItem]) -> Result<()> {
    if !overlays_dir.is_dir() {
        return Ok(());
    }
    let mut overlay_map: BTreeMap<String, OverlayEntryRaw> = BTreeMap::new();
    for path in walk_files_sorted(overlays_dir)? {
        if !path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
        {
            continue;
        }
        let raw_text = fs::read_to_string(&path)
            .with_context(|| format!("read overlay {}", path.display()))?;
        let parsed: OverlayFileRaw = toml::from_str(&raw_text)
            .with_context(|| format!("parse overlay {}", path.display()))?;
        if parsed.schema_version != 1 {
            bail!(
                "{}: unsupported overlay schema_version={}",
                path.display(),
                parsed.schema_version
            );
        }
        for entry in parsed.items {
            overlay_map.insert(entry.id.clone(), entry);
        }
    }
    for item in items {
        if let Some(ov) = overlay_map.get(&item.id) {
            if let Some(r) = ov.role {
                item.role = r;
            }
            if let Some(d) = ov.difficulty {
                item.difficulty = Some(d);
            }
            if let Some(sc) = ov.scope {
                item.scope = Some(sc);
            }
            if let Some(or_val) = ov.origin {
                item.origin = Some(or_val);
            }
            for g in &ov.guardrail {
                if !item.guardrail.contains(g) {
                    item.guardrail.push(g.clone());
                }
            }
            for f in &ov.forbidden_terms {
                if !item.forbidden_terms.contains(f) {
                    item.forbidden_terms.push(f.clone());
                }
            }
            for t in &ov.requires_tools {
                if !item.requires_tools.contains(t) {
                    item.requires_tools.push(t.clone());
                }
            }
            if let Some(s) = ov.sealed_holdout {
                item.sealed_holdout = s;
            }
            if let Some(cm) = &ov.cook_mode {
                item.cook_mode = Some(cm.clone());
            }
            if let Some(ms) = ov.max_steps {
                item.max_steps = Some(ms);
            }
            if let Some(or) = &ov.oracle {
                item.oracle = or.clone();
            }
        }
    }
    Ok(())
}

/// Detect 100%-label-correlated check `kind` giveaways across items whose eval type sets `check_kind_balance`.
pub fn check_triage_s1_check_kind_balance(items: &[BenchmarkItem]) -> Result<Vec<String>> {
    let reg = EvalTypeRegistry::load_builtin()?;
    check_kind_balance_with_registry(items, &reg)
}

pub fn check_kind_balance_with_registry(
    items: &[BenchmarkItem],
    registry: &EvalTypeRegistry,
) -> Result<Vec<String>> {
    #[derive(Default)]
    struct RoleCheckKinds {
        buggy: BTreeSet<String>,
        control: BTreeSet<String>,
        abstain: BTreeSet<String>,
    }

    static KIND_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?m)^\s*kind\s*=\s*"([^"]+)""#).expect("valid kind regex"));
    let mut by_type_suite: BTreeMap<(EvalTypeId, String), RoleCheckKinds> = BTreeMap::new();
    for item in items {
        let Ok(spec) = registry.get(&item.surface) else {
            continue;
        };
        if !spec.materialize.check_kind_balance || item.smoke || item.target.run_checks.is_empty() {
            continue;
        }
        let bucket_idx = match item.role {
            ItemRole::Buggy => 0,
            ItemRole::Control => 1,
            ItemRole::ExpectedAbstain => 2,
            _ => continue,
        };
        let Some(thread) = item.target.thread.as_deref() else {
            continue;
        };
        let Some(claim) = item.target.claim.as_deref() else {
            continue;
        };
        let card_rel = format!("threads/{thread}/cards/{claim}.md");
        let text = match &item.workspace_source {
            WorkspaceSource::Directory(ws_dir) => fs::read_to_string(ws_dir.join(&card_rel)).ok(),
            WorkspaceSource::Inline { files } => files.get(&card_rel).cloned(),
        };
        let Some(text) = text else {
            continue;
        };
        let fm = text
            .strip_prefix("+++\n")
            .and_then(|rest| rest.split("\n+++").next())
            .unwrap_or_default();
        let entry = by_type_suite
            .entry((item.surface.clone(), item.suite.clone()))
            .or_default();
        for blk in fm.split("[[checks]]").skip(1) {
            if let Some(cap) = KIND_RE.captures(blk) {
                let kind = cap[1].trim().to_ascii_lowercase();
                match bucket_idx {
                    0 => {
                        entry.buggy.insert(kind);
                    }
                    1 => {
                        entry.control.insert(kind);
                    }
                    _ => {
                        entry.abstain.insert(kind);
                    }
                }
            }
        }
    }
    let mut errors = Vec::new();
    for ((eval_type, suite), kinds) in by_type_suite {
        if !kinds.buggy.is_empty()
            && !kinds.control.is_empty()
            && kinds.buggy.is_disjoint(&kinds.control)
        {
            errors.push(format!(
                "{eval_type} ({suite}) check kind giveaway: false items use {:?} while true controls use disjoint {:?}",
                kinds.buggy, kinds.control
            ));
        }
        if !kinds.abstain.is_empty()
            && !kinds.buggy.is_empty()
            && kinds.abstain.is_disjoint(&kinds.buggy)
        {
            errors.push(format!(
                "{eval_type} ({suite}) check kind giveaway: expected_abstain items use {:?} while false items use disjoint {:?}",
                kinds.abstain, kinds.buggy
            ));
        }
        if !kinds.abstain.is_empty()
            && !kinds.control.is_empty()
            && kinds.abstain.is_disjoint(&kinds.control)
        {
            errors.push(format!(
                "{eval_type} ({suite}) check kind giveaway: expected_abstain items use {:?} while true controls use disjoint {:?}",
                kinds.abstain, kinds.control
            ));
        }
    }
    Ok(errors)
}

#[derive(Debug, Default, Clone)]
pub struct DiscoveryFilter {
    pub suites: Option<BTreeSet<String>>,
    pub splits: Option<BTreeSet<Split>>,
    pub surfaces: Option<BTreeSet<EvalTypeId>>,
    pub ids: Option<BTreeSet<String>>,
    pub difficulties: Option<BTreeSet<Difficulty>>,
    pub scopes: Option<BTreeSet<ItemScope>>,
    pub origins: Option<BTreeSet<ItemOrigin>>,
    pub include_smoke: bool,
}

fn validate_origin_provenance(
    label: &str,
    origin: Option<ItemOrigin>,
    provenance: &Provenance,
) -> Result<()> {
    if origin == Some(ItemOrigin::LlmNaturalFailure) {
        if !matches!(
            provenance.kind,
            ProvenanceKind::LlmTranscript | ProvenanceKind::WorkspacePrivate
        ) {
            bail!(
                "{label}: origin=`llm_natural_failure` requires provenance.kind = `llm_transcript` or `workspace_private`"
            );
        }
        if provenance
            .generator_family
            .as_deref()
            .unwrap_or_default()
            .trim()
            .is_empty()
        {
            bail!("{label}: origin=`llm_natural_failure` must record provenance.generator_family");
        }
        if provenance.source_ref.trim().is_empty() {
            bail!("{label}: origin=`llm_natural_failure` must record provenance.source_ref");
        }
        if provenance
            .verified_by
            .as_deref()
            .unwrap_or_default()
            .trim()
            .is_empty()
        {
            bail!("{label}: origin=`llm_natural_failure` must record provenance.verified_by");
        }
    }
    Ok(())
}

/// Resolve the active `SuiteCatalog` (`<suites_dir>/catalog.toml` when present, else built-in
/// embedded `suites/catalog.toml`).
pub fn load_catalog_for_discovery(suites_dir: Option<&Path>) -> Result<(SuiteCatalog, bool)> {
    if let Some(sdir) = suites_dir {
        let local_cat = sdir.join("catalog.toml");
        if local_cat.is_file() {
            return Ok((SuiteCatalog::load_with_override(Some(&local_cat))?, true));
        }
    }
    Ok((SuiteCatalog::load_builtin()?, false))
}

/// Recursively collect all regular files under `root` in deterministic lexicographic order.
pub fn walk_files_sorted(root: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_files(root, &mut files)?;
    files.sort();
    Ok(files)
}

fn collect_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    let mut entries: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(dir).with_context(|| format!("read_dir {}", dir.display()))? {
        let entry = entry?;
        entries.push(entry.path());
    }
    entries.sort();
    for path in entries {
        let meta =
            fs::symlink_metadata(&path).with_context(|| format!("metadata {}", path.display()))?;
        if meta.is_dir() {
            collect_files(&path, out)?;
        } else if meta.is_file() {
            out.push(path);
        }
    }
    Ok(())
}

pub fn discover_items(corpus_root: &Path, filter: &DiscoveryFilter) -> Result<Vec<BenchmarkItem>> {
    let reg = EvalTypeRegistry::load_builtin()?;
    discover_items_extended(corpus_root, None, None, &reg, filter)
}

pub fn discover_items_extended(
    corpus_root: &Path,
    suites_dir: Option<&Path>,
    overlays_dir: Option<&Path>,
    registry: &EvalTypeRegistry,
    filter: &DiscoveryFilter,
) -> Result<Vec<BenchmarkItem>> {
    let (catalog, suites_dir_has_catalog) = load_catalog_for_discovery(suites_dir)?;
    let mut all_items: Vec<(BenchmarkItem, bool)> = Vec::new();
    let mut seen_ids = BTreeSet::new();

    if corpus_root.is_dir() {
        for path in walk_files_sorted(corpus_root)? {
            if path.file_name().and_then(|n| n.to_str()) != Some("item.toml") {
                continue;
            }
            let Some(parent) = path.parent() else {
                continue;
            };
            let item = load_item_with_registry(parent, registry)?;
            if !seen_ids.insert(item.id.clone()) {
                bail!("duplicate item id `{}` at {}", item.id, path.display());
            }
            all_items.push((item, true));
        }
    }

    if let Some(sdir) = suites_dir
        && sdir.is_dir()
    {
        for path in walk_files_sorted(sdir)? {
            if path.file_name().and_then(|n| n.to_str()) == Some("catalog.toml") {
                continue;
            }
            if !path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("toml"))
            {
                continue;
            }
            for item in load_suite_file(&path, registry)? {
                if !seen_ids.insert(item.id.clone()) {
                    bail!("duplicate item id `{}` in {}", item.id, path.display());
                }
                all_items.push((item, suites_dir_has_catalog));
            }
        }
    }

    let mut flat_items: Vec<BenchmarkItem> = Vec::with_capacity(all_items.len());
    let mut require_flags: Vec<bool> = Vec::with_capacity(all_items.len());
    for (item, req) in all_items {
        flat_items.push(item);
        require_flags.push(req);
    }

    if let Some(odir) = overlays_dir {
        apply_overlays_dir(odir, &mut flat_items)?;
    }

    // Validate required taxonomy fields and catalog membership AFTER overlays have been applied.
    for (item, require_in_catalog) in flat_items.iter_mut().zip(require_flags.iter().copied()) {
        let label = item
            .source_locator
            .clone()
            .unwrap_or_else(|| item.id.clone());
        validate_origin_provenance(&label, item.origin, &item.provenance)?;
        if !item.smoke {
            if item.difficulty.is_none() {
                bail!("{label}: non-smoke item must set `difficulty` (L1..L5)");
            }
            if item.scope.is_none() {
                bail!("{label}: non-smoke item must set `scope`");
            }
            if item.origin.is_none() {
                bail!("{label}: non-smoke item must set `origin`");
            }
        }
        let resolved_ver = catalog.validate_item_membership(
            &label,
            &item.suite,
            &item.surface,
            item.suite_version,
            require_in_catalog,
        )?;
        item.suite_version = resolved_ver;
    }

    let expanded_suites = filter
        .suites
        .as_ref()
        .map(|s| catalog.expand_suite_filters(s));

    let mut items = Vec::new();
    for item in flat_items {
        if let Some(suites) = &expanded_suites
            && !suites.contains(&item.suite)
        {
            continue;
        }
        if let Some(splits) = &filter.splits
            && !splits.contains(&item.split)
        {
            continue;
        }
        if let Some(surfaces) = &filter.surfaces
            && !surfaces.contains(&item.surface)
        {
            continue;
        }
        if let Some(ids) = &filter.ids
            && !ids.contains(&item.id)
        {
            continue;
        }
        if let Some(diffs) = &filter.difficulties
            && !item.difficulty.is_some_and(|d| diffs.contains(&d))
        {
            continue;
        }
        if let Some(scopes) = &filter.scopes
            && !item.scope.is_some_and(|sc| scopes.contains(&sc))
        {
            continue;
        }
        if let Some(origins) = &filter.origins
            && !item.origin.is_some_and(|or_val| origins.contains(&or_val))
        {
            continue;
        }
        if !filter.include_smoke && item.smoke {
            continue;
        }
        items.push(item);
    }
    Ok(items)
}

fn scan_text_for_anonymization(
    item: &BenchmarkItem,
    rel_label: &str,
    text: &str,
    findings: &mut Vec<String>,
) {
    for (rule_name, pat) in ANONYMIZATION_PATTERNS.iter() {
        if item
            .allow_anonymization_exceptions
            .iter()
            .any(|ex| ex == rule_name)
        {
            continue;
        }
        for m in pat.find_iter(text) {
            findings.push(format!(
                "{}:{rel_label}: matched `{rule_name}` ({:?})",
                item.id,
                m.as_str()
            ));
        }
    }
    let lower = text.to_ascii_lowercase();
    for term in &item.forbidden_terms {
        let needle = term.trim();
        if needle.is_empty() {
            continue;
        }
        if lower.contains(&needle.to_ascii_lowercase()) {
            findings.push(format!(
                "{}:{rel_label}: matched forbidden_term ({needle:?})",
                item.id
            ));
        }
    }

    // For organic LLM failure items, automatically forbid model-vendor and generator_family leaks.
    if item.origin == Some(ItemOrigin::LlmNaturalFailure)
        && !item
            .allow_anonymization_exceptions
            .iter()
            .any(|ex| ex == "llm_generator_mention")
    {
        static LLM_VENDOR_RE: LazyLock<Regex> = LazyLock::new(|| {
            Regex::new(
                r"(?i)\b(?:claude|anthropic|openai|gpt-[0-9a-z]|chatgpt|gemini|deepseek|qwen|llama)\b",
            )
            .expect("valid llm vendor regex")
        });
        for m in LLM_VENDOR_RE.find_iter(text) {
            findings.push(format!(
                "{}:{rel_label}: matched `llm_generator_mention` ({:?})",
                item.id,
                m.as_str()
            ));
        }
        if let Some(gen_fam) = item.provenance.generator_family.as_deref() {
            let trimmed = gen_fam.trim().to_ascii_lowercase();
            if trimmed.len() >= 3 && lower.contains(&trimmed) {
                findings.push(format!(
                    "{}:{rel_label}: matched provenance.generator_family ({gen_fam:?})",
                    item.id
                ));
            }
        }
    }
}

/// Scan workspace content (directory or inline), `git_history/`, and `variant_alpha_rename/`
/// for leaked paper IDs, erratum words, or per-item `forbidden_terms`.
pub fn check_anonymization(item: &BenchmarkItem) -> Result<Vec<String>> {
    let mut findings = Vec::new();
    match &item.workspace_source {
        WorkspaceSource::Directory(ws_dir) => {
            let mut scan_roots = vec![ws_dir.clone()];
            if item.git_history_dir().is_dir() {
                scan_roots.push(item.git_history_dir());
            }
            if item.alpha_rename_dir().is_dir() {
                scan_roots.push(item.alpha_rename_dir());
            }
            for root in scan_roots {
                for path in walk_files_sorted(&root)? {
                    let rel = to_posix_rel(&path, &item.item_dir);
                    let rel_lower = rel.to_ascii_lowercase();
                    for term in &item.forbidden_terms {
                        let needle = term.trim();
                        if !needle.is_empty() && rel_lower.contains(&needle.to_ascii_lowercase()) {
                            findings.push(format!(
                                "{}:{rel}: path matched forbidden_term ({needle:?})",
                                item.id
                            ));
                        }
                    }
                    let Ok(text) = fs::read_to_string(&path) else {
                        continue;
                    };
                    scan_text_for_anonymization(item, &rel, &text, &mut findings);
                }
            }
        }
        WorkspaceSource::Inline { files } => {
            for (rel, text) in files {
                scan_text_for_anonymization(item, rel, text, &mut findings);
            }
        }
    }
    Ok(findings)
}

fn to_posix_rel(path: &Path, base: &Path) -> String {
    path.strip_prefix(base)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect::<Vec<_>>()
        .join("/")
}

/// Deterministic SHA-256 over all files inside a directory-backed item (exact legacy format).
pub fn compute_item_digest(item_dir: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    for path in walk_files_sorted(item_dir)? {
        let rel = to_posix_rel(&path, item_dir);
        let data = fs::read(&path).with_context(|| format!("read {}", path.display()))?;
        hasher.update(format!("FILE:{rel}:{}\n", data.len()).as_bytes());
        hasher.update(&data);
        hasher.update(b"\n");
    }
    Ok(hex::encode(hasher.finalize()))
}

/// Canonical deterministic SHA-256 for an inline declarative `suites/*.toml` item.
pub fn compute_inline_item_digest(item: &BenchmarkItem) -> Result<String> {
    let WorkspaceSource::Inline { files } = &item.workspace_source else {
        return compute_item_digest(&item.item_dir);
    };
    let meta = serde_json::json!({
        "id": item.id,
        "suite": item.suite,
        "suite_version": item.suite_version,
        "eval_type": item.surface,
        "split": item.split,
        "role": item.role,
        "is_negative_control": item.is_negative_control,
        "requires_eval": item.requires_eval,
        "expected_precheck_clean": item.expected_precheck_clean,
        "difficulty": item.difficulty,
        "scope": item.scope,
        "origin": item.origin,
        "guardrail": item.guardrail,
        "target": item.target,
        "provenance": item.provenance,
        "ground_truth": item.ground_truth,
        "oracle": item.oracle,
        "cook_mode": item.cook_mode,
        "max_steps": item.max_steps,
    });
    let meta_bytes = serde_json::to_vec(&meta)?;
    let mut hasher = Sha256::new();
    hasher.update(format!("INLINE_META:{}\n", meta_bytes.len()).as_bytes());
    hasher.update(&meta_bytes);
    hasher.update(b"\n");
    for (rel, content) in files {
        hasher.update(format!("FILE:{rel}:{}\n", content.len()).as_bytes());
        hasher.update(content.as_bytes());
        hasher.update(b"\n");
    }
    Ok(hex::encode(hasher.finalize()))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    #[serde(alias = "eval_type")]
    pub surface: EvalTypeId,
    pub split: Split,
    pub rel_dir: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub schema_version: u32,
    pub items: BTreeMap<String, ManifestEntry>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub eval_types: BTreeMap<EvalTypeId, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub suites: BTreeMap<String, SuiteVersion>,
}

/// Compute the canonical content SHA-256 digest of any discovered benchmark item
/// (directory-backed or declarative inline suite item).
pub fn compute_benchmark_item_digest(item: &BenchmarkItem) -> Result<String> {
    match &item.workspace_source {
        WorkspaceSource::Directory(_) => compute_item_digest(&item.item_dir),
        WorkspaceSource::Inline { .. } => compute_inline_item_digest(item),
    }
}

/// Compute a deterministic SHA-256 over the sorted `(item_id, item_sha256)` pairs,
/// `(eval_type_id, eval_type_digest)` pairs, and executed `(suite_id, suite_version)` pairs
/// for a specific run slice.
///
/// Because this hashes only the executed slice and `SuiteVersion` tracks only frozen `holdout`
/// changes, adding unrelated suites or `dev` items later never invalidates merged holdout submissions.
#[must_use]
pub fn compute_slice_digest(
    item_digests: &BTreeMap<String, String>,
    eval_types: &BTreeMap<EvalTypeId, String>,
    suite_versions: &BTreeMap<String, SuiteVersion>,
) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"autocrank-evals-slice-v1\n");
    for (id, digest) in item_digests {
        hasher.update(format!("item:{id}={digest}\n").as_bytes());
    }
    for (et, digest) in eval_types {
        hasher.update(format!("eval_type:{et}={digest}\n").as_bytes());
    }
    for (suite, ver) in suite_versions {
        hasher.update(format!("suite:{suite}={ver}\n").as_bytes());
    }
    hex::encode(hasher.finalize())
}

pub fn build_manifest(corpus_root: &Path) -> Result<Manifest> {
    let reg = EvalTypeRegistry::load_builtin()?;
    build_manifest_extended(corpus_root, None, &reg)
}

pub fn build_manifest_extended(
    corpus_root: &Path,
    suites_dir: Option<&Path>,
    registry: &EvalTypeRegistry,
) -> Result<Manifest> {
    let abs_corpus = fs::canonicalize(corpus_root)
        .with_context(|| format!("canonicalize {}", corpus_root.display()))?;
    let items = discover_items_extended(
        &abs_corpus,
        suites_dir,
        None,
        registry,
        &DiscoveryFilter {
            include_smoke: true,
            ..DiscoveryFilter::default()
        },
    )?;
    let mut entries = BTreeMap::new();
    let mut used_types = BTreeSet::new();
    let mut locked_suites: BTreeMap<String, SuiteVersion> = BTreeMap::new();
    for item in items {
        if item.split == Split::Private {
            continue;
        }
        used_types.insert(item.surface.clone());
        if let Some(ver) = item.suite_version
            && let Some(prev) = locked_suites.insert(item.suite.clone(), ver)
            && prev != ver
        {
            bail!(
                "conflicting suite versions for `{}`: `{prev}` vs `{ver}`",
                item.suite
            );
        }
        let (rel_dir, sha256) = match &item.workspace_source {
            WorkspaceSource::Directory(_) => (
                to_posix_rel(&item.item_dir, &abs_corpus),
                compute_item_digest(&item.item_dir)?,
            ),
            WorkspaceSource::Inline { .. } => (
                item.source_locator
                    .clone()
                    .unwrap_or_else(|| format!("suites/{}", item.id)),
                compute_inline_item_digest(&item)?,
            ),
        };
        entries.insert(
            item.id.clone(),
            ManifestEntry {
                surface: item.surface,
                split: item.split,
                rel_dir,
                sha256,
            },
        );
    }
    Ok(Manifest {
        schema_version: 1,
        items: entries,
        eval_types: registry.digests_for(&used_types),
        suites: locked_suites,
    })
}

pub fn verify_manifest(corpus_root: &Path, manifest_path: &Path) -> Result<Vec<String>> {
    let reg = EvalTypeRegistry::load_builtin()?;
    verify_manifest_extended(corpus_root, None, &reg, manifest_path)
}

pub fn verify_manifest_extended(
    corpus_root: &Path,
    suites_dir: Option<&Path>,
    registry: &EvalTypeRegistry,
    manifest_path: &Path,
) -> Result<Vec<String>> {
    if !manifest_path.is_file() {
        return Ok(vec![format!(
            "manifest file not found: {}",
            manifest_path.display()
        )]);
    }
    let expected: Manifest = serde_json::from_str(
        &fs::read_to_string(manifest_path)
            .with_context(|| format!("read {}", manifest_path.display()))?,
    )
    .with_context(|| format!("parse {}", manifest_path.display()))?;
    let actual = build_manifest_extended(corpus_root, suites_dir, registry)?;
    let mut errors = Vec::new();
    for (item_id, exp_meta) in &expected.items {
        match actual.items.get(item_id) {
            None => errors.push(format!("manifest item missing on disk: {item_id}")),
            Some(act_meta) if act_meta.sha256 != exp_meta.sha256 => {
                errors.push(format!(
                    "manifest hash drift for {item_id} (split={}): expected {}, got {}",
                    exp_meta.split,
                    &exp_meta.sha256[..12.min(exp_meta.sha256.len())],
                    &act_meta.sha256[..12.min(act_meta.sha256.len())]
                ));
            }
            Some(_) => {}
        }
    }
    for item_id in actual.items.keys() {
        if !expected.items.contains_key(item_id) {
            errors.push(format!("unmanifested item on disk: {item_id}"));
        }
    }
    // Check eval_type digests whenever recorded in the manifest lockfile.
    for (et_id, exp_digest) in &expected.eval_types {
        match registry.digests().get(et_id) {
            None => errors.push(format!("manifest eval_type missing in registry: {et_id}")),
            Some(act_digest) if act_digest != exp_digest => {
                errors.push(format!(
                    "manifest eval_type hash drift for `{et_id}`: expected {}, got {}",
                    &exp_digest[..12.min(exp_digest.len())],
                    &act_digest[..12.min(act_digest.len())]
                ));
            }
            Some(_) => {}
        }
    }
    // Enforce two-sided equality on suite holdout versions so bumping `suites/catalog.toml`
    // without re-locking `manifest.lock.json` is caught immediately.
    for (suite_id, exp_ver) in &expected.suites {
        match actual.suites.get(suite_id) {
            None => errors.push(format!(
                "manifest suite `{suite_id}@{exp_ver}` has no non-private items on disk"
            )),
            Some(act_ver) if act_ver != exp_ver => errors.push(format!(
                "manifest suite version drift for `{suite_id}`: locked `{exp_ver}`, catalog/disk `{act_ver}`"
            )),
            Some(_) => {}
        }
    }
    for (suite_id, act_ver) in &actual.suites {
        if !expected.suites.contains_key(suite_id) {
            errors.push(format!(
                "unmanifested suite version on disk: `{suite_id}@{act_ver}`"
            ));
        }
    }
    Ok(errors)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anonymization_lint_catches_leaks_and_passes_clean_smoke() {
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
        let items = discover_items(
            &corpus,
            &DiscoveryFilter {
                include_smoke: true,
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        assert!(items.len() >= 3);
        assert!(
            items
                .iter()
                .any(|it| it.id == "smoke-001-missing-hausdorff")
        );
        for item in &items {
            assert!(
                check_anonymization(item).unwrap().is_empty(),
                "unexpected anonymization finding in {}",
                item.id
            );
        }

        let tmp = tempfile::tempdir().unwrap();
        let item_dir = tmp.path().join("leak-001");
        fs::create_dir_all(item_dir.join("workspace")).unwrap();
        fs::write(
            item_dir.join("item.toml"),
            r#"
schema_version = 1
id = "leak-001"
suite = "referee-l2"
surface = "card_referee"
split = "dev"
forbidden_terms = ["SecretSurname"]

[target]
thread = "main"
claim = "c1"

[provenance]
kind = "smoke"

[ground_truth]
binary_label = "catch"
explanation = "test"
"#,
        )
        .unwrap();
        fs::write(
            item_dir.join("workspace").join("card.md"),
            "See arXiv:2501.12345 and Tag 01AB corrigendum by SecretSurname.",
        )
        .unwrap();
        let leak_item = load_item(&item_dir).unwrap();
        let hits = check_anonymization(&leak_item).unwrap();
        assert_eq!(hits.len(), 4);

        // Organic LLM failure items must catch vendor and generator_family leaks automatically.
        let llm_dir = tmp.path().join("llm-leak-001");
        fs::create_dir_all(llm_dir.join("workspace")).unwrap();
        fs::write(
            llm_dir.join("item.toml"),
            r#"
schema_version = 1
id = "llm-leak-001"
suite = "referee-l2"
surface = "card_referee"
split = "dev"
difficulty = "L4"
scope = "long_proof"
origin = "llm_natural_failure"

[target]
thread = "main"
claim = "c1"

[provenance]
kind = "llm_transcript"
source_ref = "cook session #42"
verified_by = "human"
generator_family = "my-custom-prover"

[ground_truth]
binary_label = "catch"
explanation = "Organic proof gap."
"#,
        )
        .unwrap();
        fs::write(
            llm_dir.join("workspace").join("card.md"),
            "Generated by Claude using my-custom-prover.",
        )
        .unwrap();
        let llm_item = load_item(&llm_dir).unwrap();
        let llm_hits = check_anonymization(&llm_item).unwrap();
        assert_eq!(
            llm_hits.len(),
            2,
            "expected vendor + generator_family hits, got {llm_hits:?}"
        );
    }

    #[test]
    fn existing_manifest_lock_has_zero_hash_drift() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let errors =
            verify_manifest(&root.join("corpus"), &root.join("manifest.lock.json")).unwrap();
        assert!(errors.is_empty(), "manifest drift detected: {errors:?}");
    }

    #[test]
    fn declarative_suite_loads_inline_card_and_blocks_injection() {
        let reg = EvalTypeRegistry::load_builtin().unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let suite_path = tmp.path().join("custom.toml");
        fs::write(
            &suite_path,
            r#"
schema_version = 1
suite = "custom-demo"
eval_type = "card_referee"
split = "dev"

[defaults]
domain = "algebra"
difficulty = "L3"
guardrail = ["char_p"]

[[items]]
id = "custom-01"
role = "buggy"
forbidden_terms = ["ForbiddenName"]

[items.card]
thread = "main"
slug = "lem1"
title = "Test Lemma"
statement = "Every ring is commutative."
proof = "Obvious."

[items.provenance]
kind = "smoke"
source_ref = "unit test"

[items.ground_truth]
binary_label = "catch"
explanation = "Matrix rings are noncommutative."
"#,
        )
        .unwrap();
        let items = load_suite_file(&suite_path, &reg).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].role, ItemRole::Buggy);
        assert_eq!(items[0].target.thread.as_deref(), Some("main"));
        assert_eq!(items[0].target.claim.as_deref(), Some("lem1"));
        assert_eq!(items[0].difficulty, Some(Difficulty::L3));
        assert_eq!(items[0].scope, Some(ItemScope::SingleCard));
        assert_eq!(items[0].origin, Some(ItemOrigin::Smoke));
        assert!(items[0].is_inline());

        // Leading `-` in target must be rejected (flag injection guard).
        let bad_target = TargetSpec {
            thread: Some("--evil".to_owned()),
            ..TargetSpec::default()
        };
        assert!(validate_target_spec("test", &bad_target).is_err());

        // Path traversal in inline file key must be rejected.
        assert!(validate_inline_rel_path("../escape.md").is_err());
        assert!(validate_inline_rel_path(".git/config").is_err());
        assert!(validate_inline_rel_path("/etc/passwd").is_err());
        assert!(validate_inline_rel_path("threads/main/cards/c1.md").is_ok());
    }

    #[test]
    fn legacy_suite_aliases_taxonomy_filters_and_out_of_repo_suites_work() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let corpus = root.join("corpus");
        let reg = EvalTypeRegistry::load_builtin().unwrap();

        // Legacy alias `v1-core` expands to both `referee-l2` (40 holdout) + `fidelity-l2` (8 holdout).
        let v1_holdout = discover_items_extended(
            &corpus,
            None,
            None,
            &reg,
            &DiscoveryFilter {
                suites: Some(BTreeSet::from(["v1-core".to_owned()])),
                splits: Some(BTreeSet::from([Split::Holdout])),
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        assert_eq!(v1_holdout.len(), 48);
        assert!(v1_holdout.iter().any(|it| it.suite == "referee-l2"));
        assert!(v1_holdout.iter().any(|it| it.suite == "fidelity-l2"));

        // Legacy alias `v2-hard` resolves to `referee-l3` (30 holdout) with locked version 1.1.
        let v2_holdout = discover_items_extended(
            &corpus,
            None,
            None,
            &reg,
            &DiscoveryFilter {
                suites: Some(BTreeSet::from(["v2-hard".to_owned()])),
                splits: Some(BTreeSet::from([Split::Holdout])),
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        assert_eq!(v2_holdout.len(), 30);
        assert!(v2_holdout.iter().all(
            |it| it.suite == "referee-l3" && it.suite_version == Some(SuiteVersion::new(1, 1))
        ));

        // Taxonomy filters (`--difficulty`, `--scope`, `--origin`) compose cleanly.
        let multi_l3_errata = discover_items_extended(
            &corpus,
            None,
            None,
            &reg,
            &DiscoveryFilter {
                difficulties: Some(BTreeSet::from([Difficulty::L3])),
                scopes: Some(BTreeSet::from([ItemScope::MultiCard])),
                origins: Some(BTreeSet::from([ItemOrigin::HumanErratum])),
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        assert_eq!(multi_l3_errata.len(), 7);
        assert!(multi_l3_errata.iter().all(|it| it.suite == "referee-l3"));

        // Out-of-repo `--suites-dir` with inline version works even when default repo `corpus/` is passed!
        let tmp = tempfile::tempdir().unwrap();
        let custom_suites = tmp.path().join("custom-suites");
        fs::create_dir_all(&custom_suites).unwrap();
        fs::write(
            custom_suites.join("adhoc.toml"),
            r#"
schema_version = 1
suite = "adhoc-l4"
version = "1.0"
eval_type = "card_referee"
split = "dev"

[defaults]
difficulty = "L4"
scope = "long_proof"
origin = "human_erratum"

[[items]]
id = "adhoc-01"
role = "buggy"

[items.card]
thread = "main"
slug = "lem"
title = "Adhoc Lemma"
statement = "Every ring is commutative."
proof = "Obvious."

[items.provenance]
kind = "erratum"
source_ref = "unit test"

[items.ground_truth]
binary_label = "catch"
explanation = "Noncommutative rings exist."
"#,
        )
        .unwrap();
        let adhoc = discover_items_extended(
            &corpus,
            Some(&custom_suites),
            None,
            &reg,
            &DiscoveryFilter {
                suites: Some(BTreeSet::from(["adhoc-l4".to_owned()])),
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        assert_eq!(adhoc.len(), 1);
        assert_eq!(adhoc[0].suite_version, Some(SuiteVersion::new(1, 0)));

        // A local `catalog.toml` inside `--suites-dir` merges with (rather than hiding) built-in
        // repo suites when default `corpus/` is loaded alongside it.
        fs::write(
            custom_suites.join("catalog.toml"),
            r#"
schema_version = 1

[[suites]]
id = "adhoc-l4"
version = "1.0"
family = "adhoc"
target_difficulty = "L4"
eval_types = ["card_referee"]
description = "Custom merged catalog test"
"#,
        )
        .unwrap();
        let base_all = discover_items_extended(
            &corpus,
            None,
            None,
            &reg,
            &DiscoveryFilter {
                include_smoke: true,
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        let merged_all = discover_items_extended(
            &corpus,
            Some(&custom_suites),
            None,
            &reg,
            &DiscoveryFilter {
                include_smoke: true,
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        assert_eq!(merged_all.len(), base_all.len() + 1);
        assert!(merged_all.iter().any(|it| it.suite == "adhoc-l4"));
        assert!(merged_all.iter().any(|it| it.suite == "referee-l3"));
        assert!(merged_all.iter().any(|it| it.suite == "referee-l4"));

        // Two-sided `manifest.suites` check catches version drift immediately.
        let mf_copy = tmp.path().join("manifest.lock.json");
        let mut mf: Manifest =
            serde_json::from_str(&fs::read_to_string(root.join("manifest.lock.json")).unwrap())
                .unwrap();
        mf.suites
            .insert("referee-l3".to_owned(), SuiteVersion::new(9, 9));
        fs::write(&mf_copy, serde_json::to_string_pretty(&mf).unwrap()).unwrap();
        let drift = verify_manifest_extended(&corpus, None, &reg, &mf_copy).unwrap();
        assert!(
            drift
                .iter()
                .any(|e| e.contains("manifest suite version drift for `referee-l3`")),
            "expected suite version drift error, got: {drift:?}"
        );
    }

    #[test]
    fn check_kind_balance_is_enforced_per_suite() {
        let reg = EvalTypeRegistry::load_builtin().unwrap();
        let make_item = |id: &str, suite: &str, is_ctrl: bool, check_kind: &str| {
            let mut files = BTreeMap::new();
            files.insert(
                "threads/main/cards/c.md".to_owned(),
                format!(
                    "+++\ntitle = \"Claim\"\nkind = \"claim\"\n\n[[checks]]\nid = \"chk\"\nkind = \"{check_kind}\"\npath = \"checks/chk.py\"\n+++\n\n## Statement\n\nStatement.\n\n## Proof\n"
                ),
            );
            BenchmarkItem {
                schema_version: 1,
                id: id.to_owned(),
                suite: suite.to_owned(),
                suite_version: Some(SuiteVersion::new(1, 0)),
                surface: EvalTypeId::parse("triage_s1").unwrap(),
                split: Split::Holdout,
                vintage: "2026".to_owned(),
                domain: "matrix_analysis".to_owned(),
                subtype: if is_ctrl {
                    "true_control_check".to_owned()
                } else {
                    "naive_check_trap".to_owned()
                },
                role: if is_ctrl {
                    ItemRole::Control
                } else {
                    ItemRole::Buggy
                },
                difficulty: Some(Difficulty::L4),
                scope: Some(ItemScope::SingleCard),
                origin: Some(if is_ctrl {
                    ItemOrigin::ValidControl
                } else {
                    ItemOrigin::ComputationalCounterexample
                }),
                guardrail: Vec::new(),
                forbidden_terms: Vec::new(),
                requires_tools: Vec::new(),
                sealed_holdout: false,
                cook_mode: None,
                max_steps: None,
                oracle: OracleConfig::default(),
                is_negative_control: is_ctrl,
                smoke: false,
                requires_eval: !is_ctrl,
                expected_precheck_clean: true,
                has_alpha_rename_variant: false,
                allow_anonymization_exceptions: Vec::new(),
                target: TargetSpec {
                    thread: Some("main".to_owned()),
                    claim: Some("c".to_owned()),
                    run_checks: vec![RunCheckSpec {
                        thread: "main".to_owned(),
                        claim: "c".to_owned(),
                        check_id: Some("chk".to_owned()),
                        sandbox: None,
                        expect_fail: false,
                    }],
                    ..TargetSpec::default()
                },
                provenance: Provenance {
                    kind: ProvenanceKind::Erratum,
                    source_ref: "unit test".to_owned(),
                    generator_family: None,
                    license_note: None,
                    verified_by: Some("human".to_owned()),
                    verified_at: None,
                },
                ground_truth: GroundTruth {
                    binary_label: Some(if is_ctrl { "pass" } else { "catch" }.to_owned()),
                    explanation: "unit test".to_owned(),
                    ..GroundTruth::default()
                },
                item_dir: PathBuf::from("/tmp/nonexistent"),
                workspace_source: WorkspaceSource::Inline { files },
                source_locator: None,
            }
        };

        // Balanced `falsify-l3` must NOT mask a disjoint check-kind giveaway inside `falsify-l4`.
        let items = vec![
            make_item("l3-f", "falsify-l3", false, "falsification"),
            make_item("l3-c", "falsify-l3", true, "falsification"),
            make_item("l4-f", "falsify-l4", false, "falsification"),
            make_item("l4-c", "falsify-l4", true, "sanity"),
        ];
        let errs = check_kind_balance_with_registry(&items, &reg).unwrap();
        assert_eq!(
            errs.len(),
            1,
            "expected exactly 1 per-suite error: {errs:?}"
        );
        assert!(errs[0].contains("triage_s1 (falsify-l4)"), "got: {errs:?}");
    }

    #[test]
    fn check_kind_balance_enforces_expected_abstain_role_buckets() {
        let reg = EvalTypeRegistry::load_builtin().unwrap();
        let make_role_item = |id: &str, role: ItemRole, check_kind: &str| {
            let is_ctrl = role == ItemRole::Control;
            let mut files = BTreeMap::new();
            files.insert(
                "threads/main/cards/c.md".to_owned(),
                format!(
                    "+++\ntitle = \"Claim\"\nkind = \"claim\"\n\n[[checks]]\nid = \"chk\"\nkind = \"{check_kind}\"\npath = \"checks/chk.py\"\n+++\n\n## Statement\n\nStatement.\n\n## Proof\n\n1. Proof.\n"
                ),
            );
            BenchmarkItem {
                schema_version: 1,
                id: id.to_owned(),
                suite: "abstain-l4".to_owned(),
                suite_version: Some(SuiteVersion::new(1, 0)),
                surface: EvalTypeId::parse("card_referee_anchored").unwrap(),
                split: Split::Holdout,
                vintage: "pre-2026".to_owned(),
                domain: "combinatorics".to_owned(),
                subtype: "truncated_check_script".to_owned(),
                role,
                difficulty: Some(Difficulty::L4),
                scope: Some(ItemScope::SingleCard),
                origin: Some(ItemOrigin::ValidControl),
                guardrail: Vec::new(),
                forbidden_terms: Vec::new(),
                requires_tools: Vec::new(),
                sealed_holdout: false,
                cook_mode: None,
                max_steps: None,
                oracle: OracleConfig::default(),
                is_negative_control: is_ctrl,
                smoke: false,
                requires_eval: false,
                expected_precheck_clean: true,
                has_alpha_rename_variant: false,
                allow_anonymization_exceptions: Vec::new(),
                target: TargetSpec {
                    thread: Some("main".to_owned()),
                    claim: Some("c".to_owned()),
                    run_checks: vec![RunCheckSpec {
                        thread: "main".to_owned(),
                        claim: "c".to_owned(),
                        check_id: Some("chk".to_owned()),
                        sandbox: None,
                        expect_fail: false,
                    }],
                    ..TargetSpec::default()
                },
                provenance: Provenance {
                    kind: ProvenanceKind::Erratum,
                    source_ref: "unit test".to_owned(),
                    generator_family: None,
                    license_note: None,
                    verified_by: Some("human".to_owned()),
                    verified_at: None,
                },
                ground_truth: GroundTruth {
                    binary_label: if role == ItemRole::ExpectedAbstain {
                        None
                    } else {
                        Some(if is_ctrl { "pass" } else { "catch" }.to_owned())
                    },
                    explanation: "unit test".to_owned(),
                    ..GroundTruth::default()
                },
                item_dir: PathBuf::from("/tmp/nonexistent"),
                workspace_source: WorkspaceSource::Inline { files },
                source_locator: None,
            }
        };

        // 1. ExpectedAbstain with `sanity` must NOT mask Buggy (`falsification`) vs Control (`sanity`).
        let masked = vec![
            make_role_item("b1", ItemRole::Buggy, "falsification"),
            make_role_item("c1", ItemRole::Control, "sanity"),
            make_role_item("a1", ItemRole::ExpectedAbstain, "sanity"),
        ];
        let errs1 = check_kind_balance_with_registry(&masked, &reg).unwrap();
        assert!(
            errs1
                .iter()
                .any(|e| e.contains("false items") && e.contains("true controls")),
            "expected Buggy-vs-Control error even with ExpectedAbstain present: {errs1:?}"
        );
        assert!(
            errs1
                .iter()
                .any(|e| e.contains("expected_abstain items") && e.contains("false items")),
            "expected ExpectedAbstain-vs-Buggy disjoint error: {errs1:?}"
        );

        // 2. Disjoint ExpectedAbstain (`sanity`) against overlapping Buggy+Control (`falsification`) is caught.
        let abs_disjoint = vec![
            make_role_item("b1", ItemRole::Buggy, "falsification"),
            make_role_item("c1", ItemRole::Control, "falsification"),
            make_role_item("a1", ItemRole::ExpectedAbstain, "sanity"),
        ];
        let errs2 = check_kind_balance_with_registry(&abs_disjoint, &reg).unwrap();
        assert_eq!(
            errs2.len(),
            2,
            "expected 2 disjoint pairs involving expected_abstain: {errs2:?}"
        );

        // 3. Overlapping across all three roles passes cleanly.
        let balanced = vec![
            make_role_item("b1", ItemRole::Buggy, "falsification"),
            make_role_item("b2", ItemRole::Buggy, "sanity"),
            make_role_item("c1", ItemRole::Control, "falsification"),
            make_role_item("c2", ItemRole::Control, "sanity"),
            make_role_item("a1", ItemRole::ExpectedAbstain, "falsification"),
            make_role_item("a2", ItemRole::ExpectedAbstain, "sanity"),
        ];
        assert!(
            check_kind_balance_with_registry(&balanced, &reg)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn validate_target_spec_rejects_against_excerpt_with_against() {
        let mut target = TargetSpec {
            thread: Some("main".to_owned()),
            claim: Some("claim-a".to_owned()),
            against_excerpt: true,
            against: Some("HEAD~1".to_owned()),
            ..TargetSpec::default()
        };
        let err = validate_target_spec("test-item", &target)
            .expect_err("against_excerpt + against must be rejected");
        assert!(err.to_string().contains("mutually exclusive"));

        target.against = None;
        assert!(validate_target_spec("test-item", &target).is_ok());

        target.against_excerpt = false;
        target.against = Some("HEAD~1".to_owned());
        assert!(validate_target_spec("test-item", &target).is_ok());
    }

    #[test]
    fn load_item_rejects_alpha_rename_with_git_history() {
        let tmp = tempfile::tempdir().unwrap();
        let item_dir = tmp.path().join("fid-conflict-01");
        fs::create_dir_all(item_dir.join("workspace")).unwrap();
        fs::create_dir_all(item_dir.join("variant_alpha_rename")).unwrap();
        fs::create_dir_all(item_dir.join("git_history").join("v1")).unwrap();
        fs::write(
            item_dir.join("item.toml"),
            r#"
schema_version = 1
id = "fid-conflict-01"
suite = "fidelity-l3"
surface = "card_fidelity"
split = "dev"
vintage = "pre-2026"
domain = "algebra"
subtype = "test"
difficulty = "L3"
scope = "single_card"
origin = "statement_revision"
has_alpha_rename_variant = true

[target]
thread = "main"
claim = "c"
against = "HEAD~1"

[provenance]
kind = "erratum"
source_ref = "unit test"

[ground_truth]
expected_verdict = "EQUIVALENT"
explanation = "unit test"
"#,
        )
        .unwrap();
        let err = load_item(&item_dir).expect_err("alpha_rename + git_history must fail");
        assert!(err.to_string().contains("incompatible with git_history/"));
    }
}
