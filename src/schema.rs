//! Schema validation, anonymization linting, and SHA-256 manifest helpers.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use anyhow::{Context, Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Surface {
    CardReferee,
    CardFidelity,
    SlotFidelity,
    SlotProof,
    SeamAudit,
    TriageS1,
    TriageS2,
    TriageS3,
}

impl Surface {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::CardReferee => "card_referee",
            Self::CardFidelity => "card_fidelity",
            Self::SlotFidelity => "slot_fidelity",
            Self::SlotProof => "slot_proof",
            Self::SeamAudit => "seam_audit",
            Self::TriageS1 => "triage_s1",
            Self::TriageS2 => "triage_s2",
            Self::TriageS3 => "triage_s3",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        match raw.trim() {
            "card_referee" => Ok(Self::CardReferee),
            "card_fidelity" => Ok(Self::CardFidelity),
            "slot_fidelity" => Ok(Self::SlotFidelity),
            "slot_proof" => Ok(Self::SlotProof),
            "seam_audit" => Ok(Self::SeamAudit),
            "triage_s1" => Ok(Self::TriageS1),
            "triage_s2" => Ok(Self::TriageS2),
            "triage_s3" => Ok(Self::TriageS3),
            other => bail!("invalid surface `{other}`"),
        }
    }
}

impl fmt::Display for Surface {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProvenanceKind {
    Smoke,
    ArxivDiff,
    Erratum,
    StacksCommit,
    KerodonCommit,
    MathlibPr,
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

#[derive(Debug, Clone, Deserialize)]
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

#[derive(Debug, Clone, Default, Deserialize)]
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
}

#[derive(Debug, Clone, Deserialize)]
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
}

#[derive(Debug, Clone, Default, Deserialize)]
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
    #[serde(default)]
    pub explanation: String,
}

#[derive(Debug, Clone, Deserialize)]
struct RawItemToml {
    schema_version: u32,
    id: String,
    #[serde(default = "default_suite")]
    suite: String,
    surface: Surface,
    split: Split,
    #[serde(default = "default_vintage")]
    vintage: String,
    #[serde(default = "default_domain")]
    domain: String,
    #[serde(default = "default_subtype")]
    subtype: String,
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
    target: TargetSpec,
    provenance: Provenance,
    ground_truth: GroundTruth,
    #[serde(default)]
    allow_anonymization_exceptions: Vec<String>,
}

fn default_suite() -> String {
    "v1-core".to_owned()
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
    pub item_dir: PathBuf,
    pub schema_version: u32,
    pub id: String,
    pub suite: String,
    pub surface: Surface,
    pub split: Split,
    pub vintage: String,
    pub domain: String,
    pub subtype: String,
    pub is_negative_control: bool,
    pub smoke: bool,
    pub requires_eval: bool,
    pub expected_precheck_clean: bool,
    pub has_alpha_rename_variant: bool,
    pub target: TargetSpec,
    pub provenance: Provenance,
    pub ground_truth: GroundTruth,
    pub allow_anonymization_exceptions: Vec<String>,
}

impl BenchmarkItem {
    #[must_use]
    pub fn workspace_dir(&self) -> PathBuf {
        self.item_dir.join("workspace")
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
        self.item_dir.join("oracle.py")
    }
}

pub const VALID_FIDELITY_VERDICTS: &[&str] =
    &["EQUIVALENT", "STRONGER", "WEAKENED", "DIFFERENT", "ABSTAIN"];

static ANONYMIZATION_PATTERNS: LazyLock<Vec<(&'static str, Regex)>> = LazyLock::new(|| {
    vec![
        (
            "arxiv_id",
            Regex::new(r"(?i)\barXiv\s*:\s*\d{4}\.\d{4,5}").expect("valid arxiv regex"),
        ),
        (
            "doi_prefix",
            Regex::new(r"\b10\.\d{4,9}/\S+").expect("valid doi regex"),
        ),
        (
            "stacks_tag",
            Regex::new(r"\bTag\s+[0-9A-Z]{4}\b").expect("valid stacks tag regex"),
        ),
        (
            "corrigendum_word",
            Regex::new(r"(?i)\b(corrigendum|erratum|errata)\b").expect("valid corrigendum regex"),
        ),
    ]
});

pub fn load_item(item_dir: &Path) -> Result<BenchmarkItem> {
    let toml_path = item_dir.join("item.toml");
    if !toml_path.is_file() {
        bail!("missing item.toml in {}", item_dir.display());
    }
    let text = fs::read_to_string(&toml_path)
        .with_context(|| format!("failed reading {}", toml_path.display()))?;
    let raw: RawItemToml =
        toml::from_str(&text).with_context(|| format!("failed parsing {}", toml_path.display()))?;

    if raw.schema_version != 1 {
        bail!(
            "{}: unsupported schema_version={} (expected 1)",
            toml_path.display(),
            raw.schema_version
        );
    }
    let item_id = raw.id.trim().to_owned();
    if item_id.is_empty() {
        bail!("{}: missing non-empty `id`", toml_path.display());
    }
    let dir_name = item_dir
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    if item_id != dir_name {
        bail!(
            "{}: `id` ({item_id}) must match directory name ({dir_name})",
            toml_path.display()
        );
    }

    if raw.split == Split::Holdout && raw.provenance.kind == ProvenanceKind::Smoke {
        bail!(
            "{}: smoke items cannot belong to holdout split",
            toml_path.display()
        );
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
        bail!(
            "{}: holdout item must record provenance.verified_by",
            toml_path.display()
        );
    }

    validate_ground_truth(
        &toml_path,
        raw.surface,
        raw.is_negative_control,
        &raw.ground_truth,
    )?;

    if raw.has_alpha_rename_variant && !item_dir.join("variant_alpha_rename").is_dir() {
        bail!(
            "{}: has_alpha_rename_variant=true but variant_alpha_rename/ missing",
            toml_path.display()
        );
    }
    if !item_dir.join("workspace").is_dir() {
        bail!("{}: missing workspace/ directory", toml_path.display());
    }

    let abs_dir = fs::canonicalize(item_dir)
        .with_context(|| format!("canonicalize {}", item_dir.display()))?;
    let smoke = raw
        .smoke
        .unwrap_or(raw.provenance.kind == ProvenanceKind::Smoke);

    Ok(BenchmarkItem {
        item_dir: abs_dir,
        schema_version: 1,
        id: item_id,
        suite: raw.suite,
        surface: raw.surface,
        split: raw.split,
        vintage: raw.vintage,
        domain: raw.domain,
        subtype: raw.subtype,
        is_negative_control: raw.is_negative_control,
        smoke,
        requires_eval: raw.requires_eval,
        expected_precheck_clean: raw.expected_precheck_clean,
        has_alpha_rename_variant: raw.has_alpha_rename_variant,
        target: raw.target,
        provenance: raw.provenance,
        ground_truth: raw.ground_truth,
        allow_anonymization_exceptions: raw.allow_anonymization_exceptions,
    })
}

fn validate_ground_truth(
    toml_path: &Path,
    surface: Surface,
    is_negative_control: bool,
    gt: &GroundTruth,
) -> Result<()> {
    match surface {
        Surface::CardReferee | Surface::SlotProof | Surface::SeamAudit | Surface::TriageS1 => {
            let lbl = gt
                .binary_label
                .as_deref()
                .unwrap_or_default()
                .trim()
                .to_ascii_lowercase();
            if lbl != "catch" && lbl != "pass" {
                bail!(
                    "{}: ground_truth.binary_label must be 'catch' or 'pass'",
                    toml_path.display()
                );
            }
            let expected_ctrl = lbl == "pass";
            if is_negative_control != expected_ctrl {
                bail!(
                    "{}: is_negative_control={is_negative_control} conflicts with ground_truth.binary_label={lbl:?}",
                    toml_path.display()
                );
            }
            if gt.explanation.trim().is_empty() {
                bail!(
                    "{}: ground_truth.explanation is required",
                    toml_path.display()
                );
            }
        }
        Surface::CardFidelity | Surface::SlotFidelity => {
            let ev = gt
                .expected_verdict
                .as_deref()
                .unwrap_or_default()
                .trim()
                .to_ascii_uppercase();
            if !VALID_FIDELITY_VERDICTS.contains(&ev.as_str()) {
                bail!(
                    "{}: ground_truth.expected_verdict={ev:?} invalid",
                    toml_path.display()
                );
            }
            if gt.explanation.trim().is_empty() {
                bail!(
                    "{}: ground_truth.explanation is required",
                    toml_path.display()
                );
            }
        }
        Surface::TriageS2 | Surface::TriageS3 => {}
    }
    Ok(())
}

/// Detect 100%-label-correlated check `kind` giveaways across non-smoke `TriageS1` items.
pub fn check_triage_s1_check_kind_balance(items: &[BenchmarkItem]) -> Result<Vec<String>> {
    static KIND_RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(?m)^\s*kind\s*=\s*"([^"]+)""#).expect("valid kind regex"));
    let mut false_kinds: BTreeSet<String> = BTreeSet::new();
    let mut true_kinds: BTreeSet<String> = BTreeSet::new();
    for item in items {
        if item.surface != Surface::TriageS1 || item.smoke || item.target.run_checks.is_empty() {
            continue;
        }
        let Some(thread) = item.target.thread.as_deref() else {
            continue;
        };
        let Some(claim) = item.target.claim.as_deref() else {
            continue;
        };
        let card_path = item
            .workspace_dir()
            .join("threads")
            .join(thread)
            .join("cards")
            .join(format!("{claim}.md"));
        let Ok(text) = fs::read_to_string(&card_path) else {
            continue;
        };
        // Inspect only `[[checks]]` sections inside TOML frontmatter.
        let fm = text
            .strip_prefix("+++\n")
            .and_then(|rest| rest.split("\n+++").next())
            .unwrap_or_default();
        for blk in fm.split("[[checks]]").skip(1) {
            if let Some(cap) = KIND_RE.captures(blk) {
                let kind = cap[1].trim().to_ascii_lowercase();
                if item.is_negative_control {
                    true_kinds.insert(kind);
                } else {
                    false_kinds.insert(kind);
                }
            }
        }
    }
    let mut errors = Vec::new();
    if !false_kinds.is_empty() && !true_kinds.is_empty() && false_kinds.is_disjoint(&true_kinds) {
        errors.push(format!(
            "triage_s1 check kind giveaway: false items use {false_kinds:?} while true controls use disjoint {true_kinds:?}"
        ));
    }
    Ok(errors)
}

#[derive(Debug, Default)]
pub struct DiscoveryFilter {
    pub suites: Option<BTreeSet<String>>,
    pub splits: Option<BTreeSet<Split>>,
    pub surfaces: Option<BTreeSet<Surface>>,
    pub ids: Option<BTreeSet<String>>,
    pub include_smoke: bool,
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
    let mut items = Vec::new();
    let mut seen_ids = BTreeSet::new();
    for path in walk_files_sorted(corpus_root)? {
        if path.file_name().and_then(|n| n.to_str()) != Some("item.toml") {
            continue;
        }
        let Some(parent) = path.parent() else {
            continue;
        };
        let item = load_item(parent)?;
        if !seen_ids.insert(item.id.clone()) {
            bail!("duplicate item id `{}` at {}", item.id, path.display());
        }
        if let Some(suites) = &filter.suites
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
        if !filter.include_smoke && item.smoke {
            continue;
        }
        items.push(item);
    }
    Ok(items)
}

/// Scan `workspace/`, `git_history/`, and `variant_alpha_rename/` for leaked paper IDs or erratum words.
pub fn check_anonymization(item: &BenchmarkItem) -> Result<Vec<String>> {
    let mut findings = Vec::new();
    let mut scan_roots = vec![item.workspace_dir()];
    if item.git_history_dir().is_dir() {
        scan_roots.push(item.git_history_dir());
    }
    if item.alpha_rename_dir().is_dir() {
        scan_roots.push(item.alpha_rename_dir());
    }

    for root in scan_roots {
        for path in walk_files_sorted(&root)? {
            let Ok(text) = fs::read_to_string(&path) else {
                continue;
            };
            let rel = to_posix_rel(&path, &item.item_dir);
            for (rule_name, pat) in ANONYMIZATION_PATTERNS.iter() {
                if item
                    .allow_anonymization_exceptions
                    .iter()
                    .any(|ex| ex == rule_name)
                {
                    continue;
                }
                for m in pat.find_iter(&text) {
                    findings.push(format!(
                        "{}:{rel}: matched `{rule_name}` ({:?})",
                        item.id,
                        m.as_str()
                    ));
                }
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

/// Deterministic SHA-256 over all files inside an item directory.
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub surface: Surface,
    pub split: Split,
    pub rel_dir: String,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    pub schema_version: u32,
    pub items: BTreeMap<String, ManifestEntry>,
}

pub fn build_manifest(corpus_root: &Path) -> Result<Manifest> {
    let abs_corpus = fs::canonicalize(corpus_root)
        .with_context(|| format!("canonicalize {}", corpus_root.display()))?;
    let items = discover_items(
        &abs_corpus,
        &DiscoveryFilter {
            include_smoke: true,
            ..DiscoveryFilter::default()
        },
    )?;
    let mut entries = BTreeMap::new();
    for item in items {
        if item.split == Split::Private {
            continue;
        }
        entries.insert(
            item.id.clone(),
            ManifestEntry {
                surface: item.surface,
                split: item.split,
                rel_dir: to_posix_rel(&item.item_dir, &abs_corpus),
                sha256: compute_item_digest(&item.item_dir)?,
            },
        );
    }
    Ok(Manifest {
        schema_version: 1,
        items: entries,
    })
}

pub fn verify_manifest(corpus_root: &Path, manifest_path: &Path) -> Result<Vec<String>> {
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
    let actual = build_manifest(corpus_root)?;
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
surface = "card_referee"
split = "dev"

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
            "See arXiv:2501.12345 and Tag 01AB corrigendum.",
        )
        .unwrap();
        let leak_item = load_item(&item_dir).unwrap();
        let hits = check_anonymization(&leak_item).unwrap();
        assert_eq!(hits.len(), 3);
    }

    #[test]
    fn manifest_roundtrip_detects_drift() {
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
        let tmp = tempfile::tempdir().unwrap();
        let manifest_path = tmp.path().join("manifest.lock.json");
        let mut built = build_manifest(&corpus).unwrap();
        assert!(built.items.len() >= 3);
        assert!(built.items.contains_key("smoke-001-missing-hausdorff"));
        fs::write(
            &manifest_path,
            serde_json::to_string_pretty(&built).unwrap(),
        )
        .unwrap();
        assert!(verify_manifest(&corpus, &manifest_path).unwrap().is_empty());

        built
            .items
            .get_mut("smoke-001-missing-hausdorff")
            .unwrap()
            .sha256 = "0".repeat(64);
        fs::write(
            &manifest_path,
            serde_json::to_string_pretty(&built).unwrap(),
        )
        .unwrap();
        let drift = verify_manifest(&corpus, &manifest_path).unwrap();
        assert_eq!(drift.len(), 1);
        assert!(drift[0].contains("manifest hash drift"));
    }
}
