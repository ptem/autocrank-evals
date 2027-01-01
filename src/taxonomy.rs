//! Canonical benchmark taxonomy (`Difficulty`, `ItemScope`, `ItemOrigin`), semantic holdout
//! suite versioning (`SuiteVersion`), and embedded suite catalog (`suites/catalog.toml`).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;
use std::str::FromStr;

use anyhow::{Context, Result, anyhow, bail};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::eval_type::EvalTypeId;

const BUILTIN_CATALOG_TOML: &str = include_str!("../suites/catalog.toml");

/// Objective item-level difficulty ladder (`L1` foundational through `L5` frontier).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Difficulty {
    L1,
    L2,
    L3,
    L4,
    L5,
}

impl Difficulty {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::L1 => "L1",
            Self::L2 => "L2",
            Self::L3 => "L3",
            Self::L4 => "L4",
            Self::L5 => "L5",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        raw.parse()
    }
}

impl fmt::Display for Difficulty {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Difficulty {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "L1" => Ok(Self::L1),
            "L2" => Ok(Self::L2),
            "L3" => Ok(Self::L3),
            "L4" => Ok(Self::L4),
            "L5" => Ok(Self::L5),
            other => bail!("invalid difficulty `{other}` (expected L1, L2, L3, L4, or L5)"),
        }
    }
}

/// Structural context and localization load of a benchmark item.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemScope {
    SingleCard,
    MultiCard,
    LongProof,
    Manuscript,
    CookLoop,
}

impl ItemScope {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::SingleCard => "single_card",
            Self::MultiCard => "multi_card",
            Self::LongProof => "long_proof",
            Self::Manuscript => "manuscript",
            Self::CookLoop => "cook_loop",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        raw.parse()
    }
}

impl fmt::Display for ItemScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ItemScope {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "single_card" => Ok(Self::SingleCard),
            "multi_card" => Ok(Self::MultiCard),
            "long_proof" => Ok(Self::LongProof),
            "manuscript" => Ok(Self::Manuscript),
            "cook_loop" => Ok(Self::CookLoop),
            other => bail!(
                "invalid scope `{other}` (expected single_card, multi_card, long_proof, manuscript, or cook_loop)"
            ),
        }
    }
}

/// Source category of the mathematical claim or flaw (separating human errata, computational
/// counterexamples, human-verified organic LLM failures, statement edits, and valid controls).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemOrigin {
    HumanErratum,
    StatementRevision,
    ComputationalCounterexample,
    LlmNaturalFailure,
    ValidControl,
    Smoke,
}

impl ItemOrigin {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::HumanErratum => "human_erratum",
            Self::StatementRevision => "statement_revision",
            Self::ComputationalCounterexample => "computational_counterexample",
            Self::LlmNaturalFailure => "llm_natural_failure",
            Self::ValidControl => "valid_control",
            Self::Smoke => "smoke",
        }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        raw.parse()
    }
}

impl fmt::Display for ItemOrigin {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for ItemOrigin {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "human_erratum" => Ok(Self::HumanErratum),
            "statement_revision" => Ok(Self::StatementRevision),
            "computational_counterexample" => Ok(Self::ComputationalCounterexample),
            "llm_natural_failure" => Ok(Self::LlmNaturalFailure),
            "valid_control" => Ok(Self::ValidControl),
            "smoke" => Ok(Self::Smoke),
            other => bail!(
                "invalid origin `{other}` (expected human_erratum, statement_revision, computational_counterexample, llm_natural_failure, valid_control, or smoke)"
            ),
        }
    }
}

/// Semantic `MAJOR.MINOR` holdout contract version for a benchmark suite.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SuiteVersion {
    pub major: u32,
    pub minor: u32,
}

impl SuiteVersion {
    #[must_use]
    pub const fn new(major: u32, minor: u32) -> Self {
        Self { major, minor }
    }

    pub fn parse(raw: &str) -> Result<Self> {
        raw.parse()
    }
}

impl fmt::Display for SuiteVersion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.major, self.minor)
    }
}

impl FromStr for SuiteVersion {
    type Err = anyhow::Error;

    fn from_str(raw: &str) -> Result<Self> {
        let Some((maj_s, min_s)) = raw.split_once('.') else {
            bail!("invalid suite version `{raw}` (expected canonical `MAJOR.MINOR`, e.g. `1.0`)");
        };
        if min_s.contains('.')
            || maj_s.is_empty()
            || min_s.is_empty()
            || !maj_s.bytes().all(|b| b.is_ascii_digit())
            || !min_s.bytes().all(|b| b.is_ascii_digit())
        {
            bail!("invalid suite version `{raw}` (expected canonical `MAJOR.MINOR`, e.g. `1.0`)");
        }
        let major: u32 = maj_s
            .parse()
            .with_context(|| format!("invalid major version in `{raw}`"))?;
        let minor: u32 = min_s
            .parse()
            .with_context(|| format!("invalid minor version in `{raw}`"))?;
        let parsed = Self { major, minor };
        if parsed.to_string() != raw {
            bail!(
                "non-canonical suite version `{raw}` (expected `{parsed}` without leading zeros)"
            );
        }
        Ok(parsed)
    }
}

impl Serialize for SuiteVersion {
    fn serialize<S: Serializer>(&self, serializer: S) -> std::result::Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for SuiteVersion {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Self::parse(&s).map_err(serde::de::Error::custom)
    }
}

fn validate_suite_slug(slug: &str, label: &str) -> Result<()> {
    let bytes = slug.as_bytes();
    let ok = bytes.len() >= 2
        && bytes.len() <= 64
        && (bytes[0].is_ascii_lowercase() || bytes[0].is_ascii_digit())
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'_'));
    if !ok {
        bail!(
            "{label}: invalid suite identifier `{slug}` (expected 2..=64 lowercase ASCII/digits/`-`/`_`)"
        );
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuiteCatalogEntry {
    pub id: String,
    pub version: SuiteVersion,
    pub family: String,
    pub target_difficulty: Difficulty,
    pub eval_types: Vec<EvalTypeId>,
    #[serde(default)]
    pub difficulty_band: Vec<Difficulty>,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub legacy_aliases: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct SuiteCatalogFileRaw {
    schema_version: u32,
    #[serde(default)]
    aliases: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    suites: Vec<SuiteCatalogEntry>,
}

/// Canonical suite catalog resolving suite holdout versions, allowed `eval_types`,
/// and legacy `--suite` input aliases.
#[derive(Debug, Clone)]
pub struct SuiteCatalog {
    suites: BTreeMap<String, SuiteCatalogEntry>,
    aliases: BTreeMap<String, Vec<String>>,
}

impl SuiteCatalog {
    pub fn load_builtin() -> Result<Self> {
        Self::load_from_str(BUILTIN_CATALOG_TOML, "builtin suites/catalog.toml")
    }

    /// Load the built-in canonical catalog and merge any additional or overridden suite entries
    /// and aliases from an optional on-disk `catalog.toml` (matching `EvalTypeRegistry::load_with_overrides`).
    pub fn load_with_override(catalog_path: Option<&Path>) -> Result<Self> {
        let mut base = Self::load_builtin()?;
        if let Some(path) = catalog_path
            && path.is_file()
        {
            let raw = fs::read_to_string(path)
                .with_context(|| format!("read suite catalog {}", path.display()))?;
            let overlay = Self::load_from_str(&raw, &path.display().to_string())?;
            for (id, entry) in overlay.suites {
                base.aliases.remove(&id);
                base.suites.insert(id, entry);
            }
            for (alias, targets) in overlay.aliases {
                if !base.suites.contains_key(&alias) {
                    base.aliases.insert(alias, targets);
                }
            }
        }
        Ok(base)
    }

    pub fn load_from_str(raw: &str, label: &str) -> Result<Self> {
        let parsed: SuiteCatalogFileRaw =
            toml::from_str(raw).with_context(|| format!("parse suite catalog {label}"))?;
        if parsed.schema_version != 1 {
            bail!(
                "{label}: unsupported suite catalog schema_version={} (expected 1)",
                parsed.schema_version
            );
        }

        let mut suites = BTreeMap::new();
        let mut aliases: BTreeMap<String, Vec<String>> = BTreeMap::new();

        for entry in parsed.suites {
            validate_suite_slug(&entry.id, label)?;
            if entry.family.trim().is_empty() {
                bail!("{label}: suite `{}` missing non-empty `family`", entry.id);
            }
            if entry.eval_types.is_empty() {
                bail!(
                    "{label}: suite `{}` must list at least one `eval_types` entry",
                    entry.id
                );
            }
            for alias in &entry.legacy_aliases {
                validate_suite_slug(alias, label)?;
                if aliases
                    .insert(alias.clone(), vec![entry.id.clone()])
                    .is_some()
                {
                    bail!("{label}: duplicate legacy alias `{alias}`");
                }
            }
            if suites.insert(entry.id.clone(), entry).is_some() {
                bail!("{label}: duplicate canonical suite id");
            }
        }

        for (alias, targets) in parsed.aliases {
            validate_suite_slug(&alias, label)?;
            if targets.is_empty() {
                bail!("{label}: alias `{alias}` must map to at least one suite");
            }
            for target in &targets {
                if !suites.contains_key(target) {
                    bail!("{label}: alias `{alias}` references unknown suite `{target}`");
                }
            }
            if aliases.insert(alias.clone(), targets).is_some() {
                bail!("{label}: duplicate legacy alias `{alias}`");
            }
        }

        for alias in aliases.keys() {
            if suites.contains_key(alias) {
                bail!("{label}: alias `{alias}` collides with canonical suite id `{alias}`");
            }
        }

        Ok(Self { suites, aliases })
    }

    #[must_use]
    pub fn get(&self, suite_id: &str) -> Option<&SuiteCatalogEntry> {
        self.suites.get(suite_id)
    }

    #[must_use]
    pub fn suites(&self) -> &BTreeMap<String, SuiteCatalogEntry> {
        &self.suites
    }

    #[must_use]
    pub fn version_for(&self, suite_id: &str) -> Option<SuiteVersion> {
        self.suites.get(suite_id).map(|e| e.version)
    }

    #[must_use]
    pub fn is_canonical(&self, suite_id: &str) -> bool {
        self.suites.contains_key(suite_id)
    }

    #[must_use]
    pub fn is_legacy_alias(&self, name: &str) -> bool {
        self.aliases.contains_key(name)
    }

    #[must_use]
    pub fn resolve_alias(&self, name: &str) -> Option<&[String]> {
        self.aliases.get(name).map(Vec::as_slice)
    }

    /// Expand requested `--suite` filter names using legacy aliases while passing canonical and
    /// out-of-catalog custom suite names through verbatim.
    #[must_use]
    pub fn expand_suite_filters(&self, requested: &BTreeSet<String>) -> BTreeSet<String> {
        let mut out = BTreeSet::new();
        for name in requested {
            if let Some(targets) = self.aliases.get(name) {
                for t in targets {
                    out.insert(t.clone());
                }
            } else {
                out.insert(name.clone());
            }
        }
        out
    }

    /// Validate that a cataloged suite entry allows `eval_type` (and agrees on inline `version`
    /// if provided). Returns an error if `suite_id` is a retired legacy alias.
    pub fn validate_item_membership(
        &self,
        label: &str,
        suite_id: &str,
        eval_type: &EvalTypeId,
        inline_version: Option<SuiteVersion>,
        require_in_catalog: bool,
    ) -> Result<Option<SuiteVersion>> {
        if let Some(targets) = self.aliases.get(suite_id) {
            bail!(
                "{label}: suite `{suite_id}` is a retired legacy alias (use canonical suite {})",
                targets.join(" or ")
            );
        }
        if let Some(entry) = self.suites.get(suite_id) {
            if !entry.eval_types.contains(eval_type) {
                let allowed = entry
                    .eval_types
                    .iter()
                    .map(EvalTypeId::as_str)
                    .collect::<Vec<_>>()
                    .join(", ");
                bail!(
                    "{label}: eval_type `{eval_type}` is not allowed in suite `{suite_id}` (allowed: {allowed})"
                );
            }
            if let Some(ver) = inline_version
                && ver != entry.version
            {
                bail!(
                    "{label}: inline suite version `{ver}` conflicts with catalog version `{}` for `{suite_id}`",
                    entry.version
                );
            }
            return Ok(Some(entry.version));
        }
        if require_in_catalog {
            let known = self.suites.keys().cloned().collect::<Vec<_>>().join(", ");
            return Err(anyhow!(
                "{label}: unknown repo suite `{suite_id}` (register it in suites/catalog.toml; active suites: {known})"
            ));
        }
        Ok(inline_version)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_catalog_loads_and_expands_legacy_aliases() {
        let cat = SuiteCatalog::load_builtin().unwrap();
        assert_eq!(cat.version_for("referee-l2"), Some(SuiteVersion::new(1, 1)));
        assert_eq!(
            cat.version_for("fidelity-l2"),
            Some(SuiteVersion::new(1, 0))
        );
        assert_eq!(cat.version_for("referee-l3"), Some(SuiteVersion::new(1, 1)));
        assert_eq!(cat.version_for("falsify-l3"), Some(SuiteVersion::new(1, 0)));
        assert_eq!(cat.version_for("referee-l4"), Some(SuiteVersion::new(1, 1)));
        assert_eq!(cat.version_for("cook-l3"), Some(SuiteVersion::new(1, 0)));
        assert_eq!(
            cat.version_for("manuscript-l3"),
            Some(SuiteVersion::new(1, 0))
        );
        assert_eq!(cat.version_for("falsify-l4"), Some(SuiteVersion::new(1, 0)));
        assert_eq!(cat.version_for("abstain-l4"), Some(SuiteVersion::new(1, 0)));
        assert_eq!(
            cat.version_for("fidelity-l3"),
            Some(SuiteVersion::new(1, 0))
        );
        assert_eq!(cat.version_for("referee-l5"), Some(SuiteVersion::new(1, 0)));
        assert_eq!(cat.version_for("referee-l1"), Some(SuiteVersion::new(1, 0)));
        assert_eq!(cat.version_for("falsify-l2"), Some(SuiteVersion::new(1, 0)));

        let expanded_v1 = cat.expand_suite_filters(&BTreeSet::from(["v1-core".to_owned()]));
        assert_eq!(
            expanded_v1,
            BTreeSet::from(["referee-l2".to_owned(), "fidelity-l2".to_owned()])
        );
        let expanded_v2 = cat.expand_suite_filters(&BTreeSet::from(["v2-hard".to_owned()]));
        assert_eq!(expanded_v2, BTreeSet::from(["referee-l3".to_owned()]));
        let expanded_v3 = cat.expand_suite_filters(&BTreeSet::from(["v3-triage-s1".to_owned()]));
        assert_eq!(expanded_v3, BTreeSet::from(["falsify-l3".to_owned()]));
        let custom = cat.expand_suite_filters(&BTreeSet::from(["my-custom-suite".to_owned()]));
        assert_eq!(custom, BTreeSet::from(["my-custom-suite".to_owned()]));
    }

    #[test]
    fn suite_version_and_taxonomy_enums_enforce_canonical_parsing() {
        assert_eq!(SuiteVersion::parse("1.0").unwrap(), SuiteVersion::new(1, 0));
        assert_eq!(
            SuiteVersion::parse("2.14").unwrap(),
            SuiteVersion::new(2, 14)
        );
        assert!(SuiteVersion::parse("01.0").is_err());
        assert!(SuiteVersion::parse("1.2.3").is_err());
        assert!(SuiteVersion::parse("1").is_err());
        assert!(SuiteVersion::parse("v1.0").is_err());

        assert_eq!(Difficulty::parse("l3").unwrap(), Difficulty::L3);
        assert!(Difficulty::L1 < Difficulty::L5);
        assert!(Difficulty::parse("L6").is_err());

        assert_eq!(
            ItemScope::parse("long_proof").unwrap(),
            ItemScope::LongProof
        );
        assert_eq!(
            ItemOrigin::parse("llm_natural_failure").unwrap(),
            ItemOrigin::LlmNaturalFailure
        );
    }
}
