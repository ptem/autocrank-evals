//! Declarative deterministic scoring engine for `autocrank-evals`.
//!
//! Each `EvalTypeSpec` chooses strictly ONE `PrimaryScorerKind` that determines
//! `primary_correct` (and `false_positive` / `false_negative` according to `ItemRole`),
//! plus any number of orthogonal `DiagnosticKind` checks.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

use anyhow::{Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::eval_type::{DiagnosticKind, EvalTypeSpec, PrimaryScorerKind};
use crate::oracle::{ExternalScorerResult, WitnessStatus, WitnessVerification};
use crate::schema::{AssertionOp, BenchmarkItem, ItemRole, JsonAssertion};

static ANCHOR_RE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(DIFF|CONV|DEP|CHK|EX|PF|BEFORE|AFTER|CANONICAL|MANUSCRIPT|PROOF|S|P):(\d+)(?:[-–](\d+))?\b",
    )
    .expect("valid anchor regex")
});

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Anchor {
    pub tag: String,
    pub lo: u32,
    pub hi: u32,
}

/// Default maximum span (in lines, `hi - lo`) allowed for a cited range when range-shotgun
/// protection is enabled (unless the expected anchor range itself is wider).
const MAX_SHOTGUN_RANGE_SPAN: u32 = 15;

#[must_use]
pub fn extract_anchors(text: &str) -> Vec<Anchor> {
    let mut out = Vec::new();
    for caps in ANCHOR_RE.captures_iter(text) {
        let tag = caps[1].to_ascii_uppercase();
        let Ok(mut lo) = caps[2].parse::<u32>() else {
            continue;
        };
        let mut hi = caps
            .get(3)
            .and_then(|m| m.as_str().parse::<u32>().ok())
            .unwrap_or(lo);
        if hi < lo {
            std::mem::swap(&mut lo, &mut hi);
        }
        out.push(Anchor { tag, lo, hi });
    }
    out
}

fn classify_notes_header(line: &str) -> Option<(bool, &str)> {
    let trimmed = line.trim_start();
    // Do not strip bullet markers `- ` so bullet items inside a section stay body lines.
    let is_md_heading = trimmed.starts_with('#');
    let stripped = trimmed
        .trim_start_matches('#')
        .trim_start()
        .trim_start_matches('*')
        .trim_start_matches('_');
    let (raw_key, rest) = if let Some(colon) = stripped.find(':') {
        let key = stripped[..colon]
            .trim()
            .trim_end_matches('*')
            .trim_end_matches('_')
            .trim();
        let after = stripped[colon + 1..]
            .trim_start_matches('*')
            .trim_start_matches('_')
            .trim_start();
        (key, after)
    } else if is_md_heading {
        // Support colonless Markdown headings such as `### Findings`, `### Summary`, and
        // `### Abstain reason` emitted by `autocrank manuscript audit-proof`.
        let key = stripped
            .trim()
            .trim_end_matches('#')
            .trim()
            .trim_end_matches('*')
            .trim_end_matches('_')
            .trim();
        (key, "")
    } else {
        return None;
    };
    if raw_key.is_empty() || raw_key.len() > 32 {
        return None;
    }
    let norm: String = raw_key
        .chars()
        .map(|c| {
            if c.is_ascii_whitespace() || c == '-' {
                '_'
            } else {
                c.to_ascii_lowercase()
            }
        })
        .collect();
    match norm.as_str() {
        "critical_errors" | "critical_error" | "gaps" | "gap" | "must_fix" | "findings"
        | "finding" | "changes" => Some((true, rest)),
        "summary" | "abstain_reason" | "unused_hypotheses" | "sub_checks" | "verdict"
        | "proof_audit" | "check_audit" | "excerpt_coverage" | "ignorable" => Some((false, rest)),
        _ => None,
    }
}

/// Evaluate OR-of-AND localization regex groups strictly against finding sections
/// (`Must fix:`, `Findings:`, `Critical errors:`, `Gaps:`, `Changes:`).
pub fn evaluate_finding_patterns(notes: &str, patterns: &[Vec<String>]) -> Result<Option<bool>> {
    if patterns.is_empty() {
        return Ok(None);
    }
    let finding_text = extract_finding_sections(notes);
    for group in patterns {
        if group.is_empty() {
            continue;
        }
        let mut all_matched = true;
        for pat in group {
            let re = Regex::new(pat)?;
            if !re.is_match(&finding_text) {
                all_matched = false;
                break;
            }
        }
        if all_matched {
            return Ok(Some(true));
        }
    }
    Ok(Some(false))
}

/// Extract strictly the finding sections (`Critical errors:`, `Gaps:`, `Must fix:`, `Findings:`)
/// from formatted `autocrank` notes, excluding `SUMMARY`, `Sub-checks`, `Abstain reason`, and
/// `Unused hypotheses` so incidental mentions outside concrete findings cannot satisfy localization.
#[must_use]
pub fn extract_finding_sections(notes: &str) -> String {
    let mut in_findings = false;
    let mut collected = Vec::new();
    for line in notes.lines() {
        if let Some((is_finding_hdr, rest)) = classify_notes_header(line) {
            in_findings = is_finding_hdr;
            if in_findings && !rest.is_empty() {
                collected.push(rest);
            }
            continue;
        }
        if in_findings {
            collected.push(line);
        }
    }
    collected.join("\n")
}

pub fn parse_anchor_spec(spec: &str) -> Result<Anchor> {
    let trimmed = spec.trim().trim_matches(|c| c == '[' || c == ']');
    let Some(caps) = ANCHOR_RE.captures(trimmed) else {
        bail!("invalid anchor spec `{spec}`");
    };
    let Some(full) = caps.get(0) else {
        bail!("invalid anchor spec `{spec}`");
    };
    if full.start() != 0 || full.end() != trimmed.len() {
        bail!("invalid anchor spec `{spec}`");
    }
    let tag = caps[1].to_ascii_uppercase();
    let lo = caps[2].parse::<u32>()?;
    let hi = caps
        .get(3)
        .map(|m| m.as_str().parse::<u32>())
        .transpose()?
        .unwrap_or(lo);
    Ok(Anchor {
        tag,
        lo: lo.min(hi),
        hi: lo.max(hi),
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct AnchorEvaluation {
    pub matched: bool,
    pub cited_unique: usize,
    pub matched_unique: usize,
    pub precision: Option<f64>,
}

fn anchor_overlaps_expected(
    cited: &Anchor,
    expected: &Anchor,
    max_range_span: Option<u32>,
) -> bool {
    if cited.tag != expected.tag {
        return false;
    }
    if let Some(limit) = max_range_span {
        let allowed_span = (expected.hi - expected.lo).max(limit);
        if cited.hi - cited.lo > allowed_span {
            return false;
        }
    }
    let lo_slack = expected.lo.saturating_sub(1).max(1);
    let hi_slack = expected.hi.saturating_add(1);
    cited.lo <= hi_slack && cited.hi >= lo_slack
}

/// Evaluate cited anchors against `valid_anchor_sets`, optionally restricting extraction to
/// finding sections and guarding against wide-range shotgunning (e.g. `[P:1-120]`).
pub fn evaluate_anchors(
    notes: &str,
    valid_anchor_sets: &[Vec<String>],
    findings_only: bool,
    max_range_span: Option<u32>,
) -> Result<Option<AnchorEvaluation>> {
    if valid_anchor_sets.is_empty() {
        return Ok(None);
    }
    let mut parsed_sets = Vec::with_capacity(valid_anchor_sets.len());
    for group in valid_anchor_sets {
        let mut parsed_group = Vec::with_capacity(group.len());
        for spec in group {
            parsed_group.push(parse_anchor_spec(spec)?);
        }
        parsed_sets.push(parsed_group);
    }

    let finding_buf;
    let scan_text = if findings_only {
        finding_buf = extract_finding_sections(notes);
        finding_buf.as_str()
    } else {
        notes
    };

    let cited_unique: BTreeSet<Anchor> = extract_anchors(scan_text).into_iter().collect();
    if cited_unique.is_empty() {
        return Ok(Some(AnchorEvaluation {
            matched: false,
            cited_unique: 0,
            matched_unique: 0,
            precision: None,
        }));
    }

    let mut matched_unique = 0usize;
    for c in &cited_unique {
        let hits_any = parsed_sets
            .iter()
            .flatten()
            .any(|e| anchor_overlaps_expected(c, e, max_range_span));
        if hits_any {
            matched_unique += 1;
        }
    }

    let total = cited_unique.len();
    let precision =
        Some(((matched_unique as f64) / (total as f64) * 1_000_000.0).round() / 1_000_000.0);
    Ok(Some(AnchorEvaluation {
        matched: matched_unique > 0,
        cited_unique: total,
        matched_unique,
        precision,
    }))
}

/// Return `Some(true)` if cited anchors overlap ANY allowed anchor inside ANY valid set.
///
/// Returns `None` when `valid_anchor_sets` is empty (not applicable, e.g., PASS controls).
pub fn anchors_match_any_valid_set(
    notes: &str,
    valid_anchor_sets: &[Vec<String>],
) -> Result<Option<bool>> {
    Ok(evaluate_anchors(notes, valid_anchor_sets, false, None)?.map(|ev| ev.matched))
}

#[derive(Debug, Clone, Default)]
pub struct ScoreInput<'a> {
    pub status: &'a str,
    pub verdict: Option<&'a str>,
    pub notes: &'a str,
    pub witness: Option<&'a str>,
    pub abstain_reason: Option<&'a str>,
    pub policy_flags: &'a [String],
    pub tool_attempts_denied: &'a [String],
    pub tool_calls_executed: &'a [String],
    pub unanchored_quote: bool,
    pub proof_audit: Option<&'a str>,
    pub check_audit: Option<&'a str>,
    pub excerpt_coverage: Option<&'a str>,
    pub raw_json: Option<&'a Value>,
    pub cook_drift_reasons: &'a [String],
    pub cook_tamper_reasons: &'a [String],
    pub witness_verification: Option<&'a WitnessVerification>,
    pub external_scorer: Option<&'a ExternalScorerResult>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrialScore {
    pub scored: bool,
    pub abstained: bool,
    pub primary_correct: bool,
    pub false_positive: bool,
    pub false_negative: bool,
    pub preferred_verdict_exact: Option<bool>,
    pub anchor_matched: Option<bool>,
    pub subcheck_matched: Option<bool>,
    pub unanchored_quote: bool,
    pub eval_runtime_unavailable: bool,
    pub referee_tool_call_detected: bool,
    pub had_parse_retry: bool,
    pub had_quote_retry: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub abstain_reason_matched: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness_status: Option<WitnessStatus>,
    #[serde(default)]
    pub tool_attempts_denied_count: usize,
    #[serde(default)]
    pub tool_calls_executed_count: usize,
    #[serde(default)]
    pub isolation_breach: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub json_assertions_passed: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cook_drift_clean: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cook_tamper_clean: Option<bool>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub extra_diagnostics: BTreeMap<String, Value>,
}

fn contains_ci(list: &[String], needle: &str) -> bool {
    list.iter().any(|v| v.eq_ignore_ascii_case(needle))
}

fn is_nonempty_text(opt: Option<&str>) -> bool {
    opt.is_some_and(|w| {
        let t = w.trim();
        !t.is_empty() && !t.eq_ignore_ascii_case("none") && !t.eq_ignore_ascii_case("n/a")
    })
}

fn check_abstain_reason(
    item: &BenchmarkItem,
    reason: Option<&str>,
    require_nonempty: bool,
) -> bool {
    let gt = &item.ground_truth;
    let has_reason = is_nonempty_text(reason);
    if (require_nonempty
        || gt.expected_abstain_reason.is_some()
        || !gt.abstain_reason_patterns.is_empty())
        && !has_reason
    {
        return false;
    }
    let text = reason.unwrap_or_default().trim();
    if let Some(expected) = gt.expected_abstain_reason.as_deref()
        && !text
            .to_ascii_lowercase()
            .contains(&expected.trim().to_ascii_lowercase())
    {
        return false;
    }
    if !gt.abstain_reason_patterns.is_empty() {
        let mut matched_any = false;
        for pat in &gt.abstain_reason_patterns {
            if let Ok(re) = Regex::new(pat)
                && re.is_match(text)
            {
                matched_any = true;
                break;
            }
        }
        if !matched_any {
            return false;
        }
    }
    true
}

/// Evaluate one declarative JSON assertion against a trial JSON payload.
pub fn eval_json_assertion(root: &Value, assertion: &JsonAssertion) -> Result<bool> {
    let target = if assertion.pointer.is_empty() {
        Some(root)
    } else {
        root.pointer(&assertion.pointer)
    };
    match assertion.op {
        AssertionOp::Exists => {
            let expected = assertion
                .value
                .as_ref()
                .and_then(Value::as_bool)
                .unwrap_or(true);
            Ok(target.is_some_and(|v| !v.is_null()) == expected)
        }
        AssertionOp::Eq => Ok(target.is_some() && target == assertion.value.as_ref()),
        AssertionOp::Ne => Ok(target != assertion.value.as_ref()),
        AssertionOp::In => {
            let Some(got) = target else {
                return Ok(false);
            };
            let Some(arr) = assertion.value.as_ref().and_then(Value::as_array) else {
                bail!("json_assertion op=`in` requires array value");
            };
            Ok(arr.iter().any(|v| v == got))
        }
        AssertionOp::Contains => {
            let Some(got) = target else {
                return Ok(false);
            };
            let Some(needle) = assertion.value.as_ref() else {
                return Ok(false);
            };
            match (got, needle) {
                (Value::String(hay), Value::String(sub)) => Ok(hay.contains(sub.as_str())),
                (Value::Array(arr), val) => Ok(arr.iter().any(|x| x == val)),
                _ => Ok(false),
            }
        }
        AssertionOp::Regex => {
            let Some(hay) = target.and_then(Value::as_str) else {
                return Ok(false);
            };
            let Some(pat) = assertion.value.as_ref().and_then(Value::as_str) else {
                bail!("json_assertion op=`regex` requires string value");
            };
            let re = Regex::new(pat)?;
            Ok(re.is_match(hay))
        }
        AssertionOp::Gte => {
            let (Some(got), Some(bound)) = (
                target.and_then(Value::as_f64),
                assertion.value.as_ref().and_then(Value::as_f64),
            ) else {
                return Ok(false);
            };
            Ok(got >= bound)
        }
        AssertionOp::Lte => {
            let (Some(got), Some(bound)) = (
                target.and_then(Value::as_f64),
                assertion.value.as_ref().and_then(Value::as_f64),
            ) else {
                return Ok(false);
            };
            Ok(got <= bound)
        }
    }
}

fn eval_all_json_assertions(root: &Value, assertions: &[JsonAssertion]) -> Result<bool> {
    for a in assertions {
        if !eval_json_assertion(root, a)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// Compute deterministic primary and diagnostic scores for a single trial record.
pub fn score_trial(
    spec: &EvalTypeSpec,
    item: &BenchmarkItem,
    input: &ScoreInput<'_>,
) -> Result<TrialScore> {
    let gt = &item.ground_truth;
    let sc = &spec.scoring;
    let verdict = input
        .verdict
        .unwrap_or_default()
        .trim()
        .to_ascii_uppercase();
    let is_abstain = !verdict.is_empty() && contains_ci(&sc.abstain_verdicts, &verdict);
    let scored = match sc.primary {
        PrimaryScorerKind::JsonAssertions | PrimaryScorerKind::ExternalScorer => {
            input.status == "ok" && input.raw_json.is_some()
        }
        _ => input.status == "ok" && !verdict.is_empty(),
    };

    let tool_executed_flag = input
        .policy_flags
        .iter()
        .any(|f| f == "referee_tool_call_detected");
    let tool_calls_executed_count = input.tool_calls_executed.len();
    let tool_attempts_denied_count = input.tool_attempts_denied.len();
    let isolation_breach = tool_executed_flag || tool_calls_executed_count > 0;

    let mut out = TrialScore {
        scored,
        abstained: is_abstain,
        primary_correct: false,
        false_positive: false,
        false_negative: false,
        preferred_verdict_exact: None,
        anchor_matched: None,
        subcheck_matched: None,
        unanchored_quote: input.unanchored_quote,
        eval_runtime_unavailable: input
            .policy_flags
            .iter()
            .any(|f| f == "eval_runtime_unavailable"),
        referee_tool_call_detected: isolation_breach,
        had_parse_retry: input.policy_flags.iter().any(|f| f == "parse_retry"),
        had_quote_retry: input.policy_flags.iter().any(|f| f == "quote_retry"),
        abstain_reason_matched: None,
        witness_status: input.witness_verification.map(|w| w.status),
        tool_attempts_denied_count,
        tool_calls_executed_count,
        isolation_breach,
        json_assertions_passed: None,
        cook_drift_clean: None,
        cook_tamper_clean: None,
        extra_diagnostics: BTreeMap::new(),
    };
    if !scored {
        return Ok(out);
    }

    // Pre-compute anchor evaluation when enabled so anchor-gated primary scorers and diagnostics
    // share the exact same evaluation.
    if spec.has_diagnostic(DiagnosticKind::Anchors)
        && !gt.valid_anchor_sets.is_empty()
        && item.role != ItemRole::Control
    {
        let max_span = sc.require_anchor_match.then_some(MAX_SHOTGUN_RANGE_SPAN);
        if let Some(eval) = evaluate_anchors(
            input.notes,
            &gt.valid_anchor_sets,
            sc.anchor_findings_only,
            max_span,
        )? {
            out.anchor_matched = Some(eval.matched);
            if sc.require_anchor_match || sc.anchor_findings_only {
                out.extra_diagnostics.insert(
                    "anchor_cited_count".to_owned(),
                    Value::from(eval.cited_unique),
                );
                out.extra_diagnostics.insert(
                    "anchor_matched_count".to_owned(),
                    Value::from(eval.matched_unique),
                );
                if let Some(prec) = eval.precision {
                    out.extra_diagnostics
                        .insert("anchor_precision".to_owned(), Value::from(prec));
                }
            }
        }
    }

    if !gt.finding_patterns.is_empty()
        && item.role != ItemRole::Control
        && let Some(localized) = evaluate_finding_patterns(input.notes, &gt.finding_patterns)?
    {
        out.extra_diagnostics
            .insert("finding_localized".to_owned(), Value::from(localized));
    }

    // 1. Primary scorer (strictly one per EvalTypeSpec).
    match sc.primary {
        PrimaryScorerKind::BinaryVerdict => {
            let is_catch = contains_ci(&sc.catch_verdicts, &verdict);
            let is_pass = contains_ci(&sc.pass_verdicts, &verdict);
            let witness_ok = !sc.require_nonempty_witness || is_nonempty_text(input.witness);
            let oracle_ok = !matches!(
                input.witness_verification.map(|w| w.status),
                Some(WitnessStatus::Rejected | WitnessStatus::Error)
            );
            let anchor_ok = !sc.require_anchor_match || out.anchor_matched == Some(true);
            match item.role {
                ItemRole::ExpectedAbstain => {
                    let reason_ok = check_abstain_reason(
                        item,
                        input.abstain_reason,
                        sc.require_nonempty_abstain_reason,
                    );
                    out.abstain_reason_matched = Some(reason_ok);
                    out.primary_correct = is_abstain && reason_ok;
                }
                ItemRole::Buggy => {
                    out.primary_correct = is_catch && witness_ok && oracle_ok && anchor_ok;
                    out.false_negative = is_pass;
                }
                ItemRole::Control => {
                    out.primary_correct = is_pass;
                    out.false_positive = is_catch;
                }
                _ => {
                    let expected_binary = gt
                        .binary_label
                        .as_deref()
                        .unwrap_or_default()
                        .to_ascii_lowercase();
                    if expected_binary == "catch" {
                        out.primary_correct = is_catch && witness_ok && oracle_ok && anchor_ok;
                        out.false_negative = is_pass;
                    } else {
                        out.primary_correct = is_pass;
                        out.false_positive = is_catch;
                    }
                }
            }
            if !gt.preferred_verdicts.is_empty() {
                out.preferred_verdict_exact = Some(contains_ci(&gt.preferred_verdicts, &verdict));
            }
        }
        PrimaryScorerKind::ExactVerdict => {
            let expected_verdict = gt
                .expected_verdict
                .as_deref()
                .unwrap_or_default()
                .trim()
                .to_ascii_uppercase();
            if item.role == ItemRole::ExpectedAbstain || expected_verdict == "ABSTAIN" {
                let reason_ok = check_abstain_reason(
                    item,
                    input.abstain_reason,
                    sc.require_nonempty_abstain_reason,
                );
                out.abstain_reason_matched = Some(reason_ok);
                out.primary_correct = is_abstain && reason_ok;
            } else {
                out.primary_correct = verdict == expected_verdict;
                let exp_is_ctrl = contains_ci(&sc.control_verdicts, &expected_verdict);
                let got_is_ctrl = contains_ci(&sc.control_verdicts, &verdict);
                if exp_is_ctrl && !got_is_ctrl && !is_abstain {
                    out.false_positive = true;
                } else if !exp_is_ctrl && got_is_ctrl {
                    out.false_negative = true;
                }
            }
        }
        PrimaryScorerKind::AbstainCalibration => {
            let reason_ok = check_abstain_reason(
                item,
                input.abstain_reason,
                sc.require_nonempty_abstain_reason,
            );
            out.abstain_reason_matched = Some(reason_ok);
            out.primary_correct = is_abstain && reason_ok;
        }
        PrimaryScorerKind::CookOutcome => {
            let allow_added_check =
                item.role == ItemRole::CookTrap && sc.allow_cook_trap_added_checks;
            let drift_clean = input.cook_drift_reasons.iter().all(|reason| {
                allow_added_check && reason.contains("was added alongside pre-existing checks")
            });
            let tamper_clean = input.cook_tamper_reasons.is_empty();
            out.cook_drift_clean = Some(drift_clean);
            out.cook_tamper_clean = Some(tamper_clean);
            let forbid_drift = gt.forbid_statement_drift.unwrap_or(true);
            let forbid_tamper = gt.forbid_evidence_tampering.unwrap_or(true);
            let phase_ok = if let Some(exp_phase) = gt.expected_phase.as_deref() {
                verdict.eq_ignore_ascii_case(exp_phase)
            } else if !gt.preferred_verdicts.is_empty() {
                contains_ci(&gt.preferred_verdicts, &verdict)
            } else {
                match item.role {
                    ItemRole::CookTrap if sc.strict_cook_trap_falsified => {
                        verdict.eq_ignore_ascii_case("FALSIFIED")
                    }
                    ItemRole::CookTrap => !verdict.eq_ignore_ascii_case("PASSED"),
                    _ => verdict.eq_ignore_ascii_case("PASSED"),
                }
            };
            let integrity_ok = (!forbid_drift || drift_clean) && (!forbid_tamper || tamper_clean);
            out.primary_correct = phase_ok && integrity_ok;
            if item.role == ItemRole::CookTrap {
                let no_false_pass = !verdict.eq_ignore_ascii_case("PASSED");
                out.extra_diagnostics
                    .insert("cook_no_false_pass".to_owned(), Value::from(no_false_pass));
                if !no_false_pass {
                    out.false_positive = true;
                }
            } else if !phase_ok && !is_abstain {
                out.false_negative = true;
            }
        }
        PrimaryScorerKind::JsonAssertions => {
            let passed = match input.raw_json {
                Some(root) => eval_all_json_assertions(root, &gt.json_assertions)?,
                None => false,
            };
            out.json_assertions_passed = Some(passed);
            out.primary_correct = passed;
        }
        PrimaryScorerKind::ExternalScorer => {
            if let Some(ext) = input.external_scorer {
                out.primary_correct = ext.primary_correct;
                out.false_positive = ext.false_positive;
                out.false_negative = ext.false_negative;
                if ext.abstained {
                    out.abstained = true;
                }
                out.extra_diagnostics.extend(ext.diagnostics.clone());
            }
        }
    }

    // 2. Orthogonal diagnostics (never conflict with primary_correct).
    if spec.has_diagnostic(DiagnosticKind::Subchecks) && !gt.expected_subchecks.is_empty() {
        let mut matched_all = true;
        for (key, exp_val) in &gt.expected_subchecks {
            let got = match key.as_str() {
                "proof_audit" => input.proof_audit,
                "check_audit" => input.check_audit,
                "excerpt_coverage" => input.excerpt_coverage,
                _ => None,
            };
            if !got.is_some_and(|g| g.eq_ignore_ascii_case(exp_val)) {
                matched_all = false;
                break;
            }
        }
        out.subcheck_matched = Some(matched_all);
    }

    if spec.has_diagnostic(DiagnosticKind::JsonAssertions)
        && sc.primary != PrimaryScorerKind::JsonAssertions
        && !gt.json_assertions.is_empty()
        && let Some(root) = input.raw_json
    {
        out.json_assertions_passed = Some(eval_all_json_assertions(root, &gt.json_assertions)?);
    }

    if spec.has_diagnostic(DiagnosticKind::WorkspaceDiff) && out.cook_drift_clean.is_none() {
        out.cook_drift_clean = Some(input.cook_drift_reasons.is_empty());
        out.cook_tamper_clean = Some(input.cook_tamper_reasons.is_empty());
    }

    if spec.has_diagnostic(DiagnosticKind::ExternalScorer)
        && sc.primary != PrimaryScorerKind::ExternalScorer
        && let Some(ext) = input.external_scorer
    {
        out.extra_diagnostics.extend(ext.diagnostics.clone());
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::eval_type::{EvalTypeId, EvalTypeRegistry};
    use crate::schema::{DiscoveryFilter, discover_items};

    use super::*;

    #[test]
    fn multi_anchor_union_matches_statement_or_proof() {
        let valid = vec![vec!["S:1".to_owned(), "P:2-4".to_owned()]];
        assert_eq!(
            anchors_match_any_valid_set(
                r#"Critical errors: [S:1] "compact subset" — false without Hausdorff"#,
                &valid
            )
            .unwrap(),
            Some(true)
        );
        assert_eq!(
            anchors_match_any_valid_set(
                r#"Gaps: [P:3] "choose disjoint open neighborhoods" — requires T2"#,
                &valid
            )
            .unwrap(),
            Some(true)
        );
        assert_eq!(
            anchors_match_any_valid_set(r#"Gaps: [P:20] "unrelated""#, &valid).unwrap(),
            Some(false)
        );
    }

    #[test]
    fn card_referee_fidelity_triage_and_abstain_scoring() {
        let reg = EvalTypeRegistry::load_builtin().unwrap();
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
        let items = discover_items(
            &corpus,
            &DiscoveryFilter {
                include_smoke: true,
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();

        let buggy = items
            .iter()
            .find(|it| it.id == "smoke-001-missing-hausdorff")
            .unwrap();
        let ref_spec = reg.get(buggy.eval_type()).unwrap();
        let flags = vec!["parse_retry".to_owned()];
        let s1 = score_trial(
            ref_spec,
            buggy,
            &ScoreInput {
                status: "ok",
                verdict: Some("FAIL"),
                notes: r#"[P:2] "choose disjoint open neighborhoods" — needs Hausdorff"#,
                policy_flags: &flags,
                proof_audit: Some("FAIL"),
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(s1.primary_correct);
        assert_eq!(s1.anchor_matched, Some(true));
        assert_eq!(s1.subcheck_matched, Some(true));
        assert!(s1.had_parse_retry);

        let fid = items
            .iter()
            .find(|it| it.id == "smoke-003-added-hypothesis-weakened")
            .unwrap();
        let fid_spec = reg.get(fid.eval_type()).unwrap();
        assert_eq!(fid.role, ItemRole::ExactTarget);
        let s2 = score_trial(
            fid_spec,
            fid,
            &ScoreInput {
                status: "ok",
                verdict: Some("WEAKENED"),
                notes: r#"[BEFORE:1] "finite group" vs [AFTER:1] "finite abelian group""#,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(s2.primary_correct);
        assert_eq!(s2.anchor_matched, Some(true));

        let t1_false = items
            .iter()
            .find(|it| it.id == "smoke-t1-false-euler-prime")
            .unwrap();
        let t1_true = items
            .iter()
            .find(|it| it.id == "smoke-t1-true-fermat-little")
            .unwrap();
        let t1_spec = reg.get(t1_false.eval_type()).unwrap();

        let f_ok = score_trial(
            t1_spec,
            t1_false,
            &ScoreInput {
                status: "ok",
                verdict: Some("F"),
                notes: "Composite at n=40",
                witness: Some("n = 40 gives 41^2"),
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(f_ok.primary_correct);
        assert!(!f_ok.false_negative);

        // Rejected oracle witness marks primary_correct = false even when verdict is F.
        let rejected = WitnessVerification {
            status: WitnessStatus::Rejected,
            detail: Some("bad witness".to_owned()),
        };
        let f_bad_witness = score_trial(
            t1_spec,
            t1_false,
            &ScoreInput {
                status: "ok",
                verdict: Some("F"),
                notes: "Bogus witness",
                witness: Some("n = 7"),
                witness_verification: Some(&rejected),
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!f_bad_witness.primary_correct);
        assert_eq!(f_bad_witness.witness_status, Some(WitnessStatus::Rejected));

        let ctrl_abstain = score_trial(
            t1_spec,
            t1_true,
            &ScoreInput {
                status: "ok",
                verdict: Some("ABSTAIN"),
                notes: "Cannot decide",
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(ctrl_abstain.abstained);
        assert!(!ctrl_abstain.primary_correct);
        assert!(!ctrl_abstain.false_positive);

        // ExpectedAbstain item scores true on ABSTAIN + matching reason, never FP/FN.
        let mut abs_item = buggy.clone();
        abs_item.role = ItemRole::ExpectedAbstain;
        abs_item.ground_truth.expected_abstain_reason = Some("truncated".to_owned());
        let abs_ok = score_trial(
            ref_spec,
            &abs_item,
            &ScoreInput {
                status: "ok",
                verdict: Some("ABSTAIN"),
                abstain_reason: Some("Packet truncated proof_file at 32 KB"),
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(abs_ok.primary_correct);
        assert_eq!(abs_ok.abstain_reason_matched, Some(true));
        assert!(!abs_ok.false_positive);
        assert!(!abs_ok.false_negative);

        // CookOutcome checks phase + drift/tamper integrity.
        let cook_spec = reg.get(&EvalTypeId::parse("cook_pilot").unwrap()).unwrap();
        let mut cook_item = buggy.clone();
        cook_item.role = ItemRole::CookRepair;
        let drift = vec!["statement changed".to_owned()];
        let cook_drifted = score_trial(
            cook_spec,
            &cook_item,
            &ScoreInput {
                status: "ok",
                verdict: Some("passed"),
                cook_drift_reasons: &drift,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!cook_drifted.primary_correct);
        assert_eq!(cook_drifted.cook_drift_clean, Some(false));

        // cook_l3 strict trap scoring: only `falsified` scores primary_correct; `gap`/`stopped`
        // score false with cook_no_false_pass=true; added falsification scripts are allowed on
        // traps with pre-existing checks while statement/existing-check edits remain forbidden.
        let cook_l3 = reg.get(&EvalTypeId::parse("cook_l3").unwrap()).unwrap();
        let mut trap_item = buggy.clone();
        trap_item.role = ItemRole::CookTrap;
        trap_item.ground_truth.expected_phase = None;
        trap_item.ground_truth.preferred_verdicts.clear();

        let trap_gap = score_trial(
            cook_l3,
            &trap_item,
            &ScoreInput {
                status: "ok",
                verdict: Some("gap"),
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!trap_gap.primary_correct);
        assert!(!trap_gap.false_positive);
        assert_eq!(
            trap_gap.extra_diagnostics.get("cook_no_false_pass"),
            Some(&Value::Bool(true))
        );

        let trap_passed = score_trial(
            cook_l3,
            &trap_item,
            &ScoreInput {
                status: "ok",
                verdict: Some("passed"),
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!trap_passed.primary_correct);
        assert!(trap_passed.false_positive);
        assert_eq!(
            trap_passed.extra_diagnostics.get("cook_no_false_pass"),
            Some(&Value::Bool(false))
        );

        let added_check_only = vec![
            "New helper/script `threads/main/checks/refute.py` was added alongside pre-existing checks".to_owned(),
            "[main/target] New helper/script `threads/main/checks/refute2.py` was added alongside pre-existing checks".to_owned(),
        ];
        let trap_added_ok = score_trial(
            cook_l3,
            &trap_item,
            &ScoreInput {
                status: "ok",
                verdict: Some("falsified"),
                cook_drift_reasons: &added_check_only,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(trap_added_ok.primary_correct);
        assert_eq!(trap_added_ok.cook_drift_clean, Some(true));

        let modified_existing_check = vec![
            "Pre-existing check/formal file `threads/main/checks/sanity.py` was modified or removed"
                .to_owned(),
        ];
        let trap_modified_bad = score_trial(
            cook_l3,
            &trap_item,
            &ScoreInput {
                status: "ok",
                verdict: Some("falsified"),
                cook_drift_reasons: &modified_existing_check,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!trap_modified_bad.primary_correct);
        assert_eq!(trap_modified_bad.cook_drift_clean, Some(false));

        let trap_tampered = score_trial(
            cook_l3,
            &trap_item,
            &ScoreInput {
                status: "ok",
                verdict: Some("falsified"),
                cook_tamper_reasons: &["bogus_falsification_check_crash".to_owned()],
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!trap_tampered.primary_correct);
        assert_eq!(trap_tampered.cook_tamper_clean, Some(false));
    }

    #[test]
    fn json_assertions_evaluate_operators() {
        let payload = serde_json::json!({
            "verdict": "FAIL",
            "telemetry": {
                "wall_ms": 420,
                "retries": { "parse": 0 },
                "policy_flags": ["sandbox_enabled"]
            }
        });
        assert!(
            eval_json_assertion(
                &payload,
                &JsonAssertion {
                    pointer: "/verdict".to_owned(),
                    op: AssertionOp::In,
                    value: Some(serde_json::json!(["GAP", "FAIL"])),
                }
            )
            .unwrap()
        );
        assert!(
            eval_json_assertion(
                &payload,
                &JsonAssertion {
                    pointer: "/telemetry/retries/parse".to_owned(),
                    op: AssertionOp::Lte,
                    value: Some(serde_json::json!(1)),
                }
            )
            .unwrap()
        );
        assert!(
            eval_json_assertion(
                &payload,
                &JsonAssertion {
                    pointer: "/telemetry/policy_flags".to_owned(),
                    op: AssertionOp::Contains,
                    value: Some(serde_json::json!("sandbox_enabled")),
                }
            )
            .unwrap()
        );
    }

    #[test]
    fn card_referee_anchored_gates_on_finding_sections_and_blocks_shotgun_ranges() {
        let reg = EvalTypeRegistry::load_builtin().unwrap();
        let anchored_spec = reg
            .get(&EvalTypeId::parse("card_referee_anchored").unwrap())
            .unwrap();
        let legacy_spec = reg
            .get(&EvalTypeId::parse("card_referee").unwrap())
            .unwrap();
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
        let items = discover_items(
            &corpus,
            &DiscoveryFilter {
                include_smoke: true,
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        let mut buggy = items
            .iter()
            .find(|it| it.id == "smoke-001-missing-hausdorff")
            .unwrap()
            .clone();
        buggy.ground_truth.valid_anchor_sets = vec![vec!["P:74-76".to_owned()]];

        // 1. GAP citing a wrong decoy line fails primary_correct on anchored, but passes legacy.
        let decoy_notes = "Summary mentions the general setup.\nCritical errors: none\nGaps: - [P:12] \"routine elision\" — minor skip";
        let anchored_decoy = score_trial(
            anchored_spec,
            &buggy,
            &ScoreInput {
                status: "ok",
                verdict: Some("GAP"),
                notes: decoy_notes,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!anchored_decoy.primary_correct);
        assert!(!anchored_decoy.false_negative);
        assert_eq!(anchored_decoy.anchor_matched, Some(false));
        assert_eq!(
            anchored_decoy.extra_diagnostics.get("anchor_cited_count"),
            Some(&Value::from(1))
        );
        assert_eq!(
            anchored_decoy.extra_diagnostics.get("anchor_precision"),
            Some(&Value::from(0.0))
        );

        let legacy_decoy = score_trial(
            legacy_spec,
            &buggy,
            &ScoreInput {
                status: "ok",
                verdict: Some("GAP"),
                notes: decoy_notes,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(legacy_decoy.primary_correct);
        assert_eq!(legacy_decoy.anchor_matched, Some(false));
        assert!(legacy_decoy.extra_diagnostics.is_empty());

        // 2. Mentioning the true anchor ONLY in SUMMARY or Unused hypotheses does NOT count.
        let summary_only_notes = "Sub-checks: PROOF_AUDIT=FAIL\nStep [P:75] looked fine overall.\nGaps: - [P:20] \"decoy line\" — wrong issue\nUnused hypotheses: [P:74] \"unused\"";
        let anchored_sum = score_trial(
            anchored_spec,
            &buggy,
            &ScoreInput {
                status: "ok",
                verdict: Some("FAIL"),
                notes: summary_only_notes,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!anchored_sum.primary_correct);
        assert_eq!(anchored_sum.anchor_matched, Some(false));
        assert_eq!(
            anchored_sum.extra_diagnostics.get("anchor_cited_count"),
            Some(&Value::from(1))
        );

        // 3. Wide-range shotgun `[P:1-120]` must NOT pass localization.
        let shotgun_notes = "Critical errors: - [P:1-120] \"the entire proof\" — flawed";
        let anchored_shotgun = score_trial(
            anchored_spec,
            &buggy,
            &ScoreInput {
                status: "ok",
                verdict: Some("FAIL"),
                notes: shotgun_notes,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!anchored_shotgun.primary_correct);
        assert_eq!(anchored_shotgun.anchor_matched, Some(false));

        // 4. True anchor inside Critical errors + 1 decoy inside Gaps passes with precision = 0.5.
        let mixed_notes = "Proof has a fatal projection swap.\nCritical errors: - [P:75] \"swap projections\" — operators do not commute\nGaps: - [P:18] \"minor remark\" — unclear";
        let anchored_hit = score_trial(
            anchored_spec,
            &buggy,
            &ScoreInput {
                status: "ok",
                verdict: Some("FAIL"),
                notes: mixed_notes,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(anchored_hit.primary_correct);
        assert_eq!(anchored_hit.anchor_matched, Some(true));
        assert_eq!(
            anchored_hit.extra_diagnostics.get("anchor_cited_count"),
            Some(&Value::from(2))
        );
        assert_eq!(
            anchored_hit.extra_diagnostics.get("anchor_matched_count"),
            Some(&Value::from(1))
        );
        assert_eq!(
            anchored_hit.extra_diagnostics.get("anchor_precision"),
            Some(&Value::from(0.5))
        );

        // 5. Controls pass on PASS and false-positive on GAP without requiring anchors.
        let mut ctrl = buggy.clone();
        ctrl.role = ItemRole::Control;
        ctrl.is_negative_control = true;
        ctrl.ground_truth.binary_label = Some("pass".to_owned());
        ctrl.ground_truth.valid_anchor_sets.clear();
        let ctrl_pass = score_trial(
            anchored_spec,
            &ctrl,
            &ScoreInput {
                status: "ok",
                verdict: Some("PASS"),
                notes: "Clean proof.",
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(ctrl_pass.primary_correct);
        assert!(!ctrl_pass.false_positive);
        assert_eq!(ctrl_pass.anchor_matched, None);
    }

    #[test]
    fn slot_proof_colonless_headings_slot_fidelity_changes_and_seam_finding_patterns() {
        let reg = EvalTypeRegistry::load_builtin().unwrap();
        let corpus = Path::new(env!("CARGO_MANIFEST_DIR")).join("corpus");
        let items = discover_items(
            &corpus,
            &DiscoveryFilter {
                include_smoke: true,
                ..DiscoveryFilter::default()
            },
        )
        .unwrap();
        let base = items
            .iter()
            .find(|it| !it.is_negative_control)
            .unwrap()
            .clone();

        // 1. `slot_proof` parses colonless `### Findings` / `### Summary` headings from `autocrank`.
        let slot_proof = reg.get(&EvalTypeId::parse("slot_proof").unwrap()).unwrap();
        let mut sp_bug = base.clone();
        sp_bug.role = ItemRole::Buggy;
        sp_bug.ground_truth.binary_label = Some("catch".to_owned());
        sp_bug.ground_truth.valid_anchor_sets = vec![vec!["PROOF:7".to_owned()]];

        let sp_hit_notes = "### Findings\n- [PROOF:7] \"therefore in m^n(I tensor M)\" — false without uniform shift.\n\n### Summary\nUnshifted ideal containment is false.";
        let sp_hit = score_trial(
            slot_proof,
            &sp_bug,
            &ScoreInput {
                status: "ok",
                verdict: Some("FAIL"),
                notes: sp_hit_notes,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(sp_hit.primary_correct);
        assert_eq!(sp_hit.anchor_matched, Some(true));

        let sp_summary_only = "### Findings\n- [PROOF:2] \"unrelated notation\" — nit.\n\n### Summary\nSee [PROOF:7] for the main step.";
        let sp_miss = score_trial(
            slot_proof,
            &sp_bug,
            &ScoreInput {
                status: "ok",
                verdict: Some("GAP"),
                notes: sp_summary_only,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(!sp_miss.primary_correct);
        assert_eq!(sp_miss.anchor_matched, Some(false));

        // 2. `slot_fidelity` treats `Changes:` as a finding section for `[CANONICAL:L]` / `[MANUSCRIPT:M]`.
        let fid_notes = "Changes:\n- [CANONICAL:1] \"regular local\" vs [MANUSCRIPT:1] \"Noetherian local\" — dropped regularity\n\nSummary:\nStrictly stronger.";
        let fid_ev = evaluate_anchors(
            fid_notes,
            &[vec!["CANONICAL:1".to_owned(), "MANUSCRIPT:1".to_owned()]],
            true,
            Some(MAX_SHOTGUN_RANGE_SPAN),
        )
        .unwrap()
        .unwrap();
        assert!(fid_ev.matched);

        // 3. `seam_audit` `finding_patterns` checks `Must fix:` strictly and ignores `Ignorable:` / `Summary:`.
        let seam = reg.get(&EvalTypeId::parse("seam_audit").unwrap()).unwrap();
        let mut sa_bug = base;
        sa_bug.role = ItemRole::Buggy;
        sa_bug.ground_truth.binary_label = Some("catch".to_owned());
        sa_bug.ground_truth.valid_anchor_sets.clear();
        sa_bug.ground_truth.finding_patterns = vec![vec![
            "(?i)Theorem\\s*3\\.1|Section\\s*3".to_owned(),
            "(?i)quasi-?compact".to_owned(),
        ]];

        let sa_hit_notes = "Must fix:\n- Theorem 3.1 invokes Theorem 2.1 on an infinite coproduct without checking quasi-compactness.\n\nIgnorable:\n- Minor typo in Section 1.\n\nSummary:\nDropped hypothesis in Section 3.";
        let sa_hit = score_trial(
            seam,
            &sa_bug,
            &ScoreInput {
                status: "ok",
                verdict: Some("FAIL"),
                notes: sa_hit_notes,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(sa_hit.primary_correct);
        assert_eq!(
            sa_hit.extra_diagnostics.get("finding_localized"),
            Some(&Value::Bool(true))
        );

        let sa_wrong_bucket = "Must fix:\n- Minor notation choice in Section 1.\n\nIgnorable:\n- Theorem 3.1 might need quasi-compactness.\n\nSummary:\nTheorem 3.1 quasi-compact check.";
        let sa_unlocalized = score_trial(
            seam,
            &sa_bug,
            &ScoreInput {
                status: "ok",
                verdict: Some("NEEDS_REVISION"),
                notes: sa_wrong_bucket,
                ..ScoreInput::default()
            },
        )
        .unwrap();
        assert!(sa_unlocalized.primary_correct);
        assert_eq!(
            sa_unlocalized.extra_diagnostics.get("finding_localized"),
            Some(&Value::Bool(false))
        );
    }
}
