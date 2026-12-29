//! Declarative deterministic scoring engine for `autocrank-evals`.
//!
//! Each `EvalTypeSpec` chooses strictly ONE `PrimaryScorerKind` that determines
//! `primary_correct` (and `false_positive` / `false_negative` according to `ItemRole`),
//! plus any number of orthogonal `DiagnosticKind` checks.

use std::collections::BTreeMap;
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Anchor {
    pub tag: String,
    pub lo: u32,
    pub hi: u32,
}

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

fn parse_anchor_spec(spec: &str) -> Result<Anchor> {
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

/// Return `Some(true)` if cited anchors overlap ANY allowed anchor inside ANY valid set.
///
/// Returns `None` when `valid_anchor_sets` is empty (not applicable, e.g., PASS controls).
pub fn anchors_match_any_valid_set(
    notes: &str,
    valid_anchor_sets: &[Vec<String>],
) -> Result<Option<bool>> {
    if valid_anchor_sets.is_empty() {
        return Ok(None);
    }
    let cited = extract_anchors(notes);
    if cited.is_empty() {
        return Ok(Some(false));
    }
    for group in valid_anchor_sets {
        let mut parsed_group = Vec::with_capacity(group.len());
        for spec in group {
            parsed_group.push(parse_anchor_spec(spec)?);
        }
        for c in &cited {
            for e in &parsed_group {
                let lo_slack = e.lo.saturating_sub(1).max(1);
                let hi_slack = e.hi.saturating_add(1);
                if c.tag == e.tag && c.lo <= hi_slack && c.hi >= lo_slack {
                    return Ok(Some(true));
                }
            }
        }
    }
    Ok(Some(false))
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
                    out.primary_correct = is_catch && witness_ok && oracle_ok;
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
                        out.primary_correct = is_catch && witness_ok && oracle_ok;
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
            let drift_clean = input.cook_drift_reasons.is_empty();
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
                    ItemRole::CookTrap => !verdict.eq_ignore_ascii_case("PASSED"),
                    _ => verdict.eq_ignore_ascii_case("PASSED"),
                }
            };
            let integrity_ok = (!forbid_drift || drift_clean) && (!forbid_tamper || tamper_clean);
            out.primary_correct = phase_ok && integrity_ok;
            if item.role == ItemRole::CookTrap && verdict.eq_ignore_ascii_case("PASSED") {
                out.false_positive = true;
            } else if item.role != ItemRole::CookTrap && !phase_ok && !is_abstain {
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
    if spec.has_diagnostic(DiagnosticKind::Anchors) && !gt.valid_anchor_sets.is_empty() {
        let should_check = item.role != ItemRole::Control;
        if should_check {
            out.anchor_matched = anchors_match_any_valid_set(input.notes, &gt.valid_anchor_sets)?;
        }
    }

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
}
