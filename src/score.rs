//! Deterministic scoring engine for `autocrank-evals` trial records.

use std::sync::LazyLock;

use anyhow::{Result, bail};
use regex::Regex;
use serde::{Deserialize, Serialize};

use crate::schema::{BenchmarkItem, Surface};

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
                // Allow +/- 1 line slack to match autocrank's anchored line window.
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
    pub policy_flags: &'a [String],
    pub unanchored_quote: bool,
    pub proof_audit: Option<&'a str>,
    pub check_audit: Option<&'a str>,
    pub excerpt_coverage: Option<&'a str>,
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
}

/// Compute deterministic primary and diagnostic scores for a single trial record.
pub fn score_trial(item: &BenchmarkItem, input: &ScoreInput<'_>) -> Result<TrialScore> {
    let gt = &item.ground_truth;
    let verdict = input.verdict.unwrap_or_default().to_ascii_uppercase();
    let scored = input.status == "ok" && !verdict.is_empty();

    let mut out = TrialScore {
        scored,
        abstained: verdict == "ABSTAIN",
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
        referee_tool_call_detected: input
            .policy_flags
            .iter()
            .any(|f| f == "referee_tool_call_detected"),
        had_parse_retry: input.policy_flags.iter().any(|f| f == "parse_retry"),
        had_quote_retry: input.policy_flags.iter().any(|f| f == "quote_retry"),
    };
    if !scored {
        return Ok(out);
    }

    match item.surface {
        Surface::CardReferee | Surface::SlotProof => {
            let expected_binary = gt
                .binary_label
                .as_deref()
                .unwrap_or_default()
                .to_ascii_lowercase();
            let is_catch = matches!(verdict.as_str(), "GAP" | "FAIL");
            let is_pass = verdict == "PASS";
            if expected_binary == "catch" {
                out.primary_correct = is_catch;
                out.false_negative = is_pass;
            } else {
                out.primary_correct = is_pass;
                out.false_positive = is_catch;
            }

            if !gt.preferred_verdicts.is_empty() {
                out.preferred_verdict_exact = Some(
                    gt.preferred_verdicts
                        .iter()
                        .any(|v| v.eq_ignore_ascii_case(&verdict)),
                );
            }

            if expected_binary == "catch" && !gt.valid_anchor_sets.is_empty() {
                out.anchor_matched =
                    anchors_match_any_valid_set(input.notes, &gt.valid_anchor_sets)?;
            }

            if !gt.expected_subchecks.is_empty() {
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
        }
        Surface::SeamAudit => {
            let expected_binary = gt
                .binary_label
                .as_deref()
                .unwrap_or_default()
                .to_ascii_lowercase();
            let is_catch = matches!(verdict.as_str(), "NEEDS_REVISION" | "FAIL");
            let is_pass = verdict == "PASS";
            if expected_binary == "catch" {
                out.primary_correct = is_catch;
                out.false_negative = is_pass;
            } else {
                out.primary_correct = is_pass;
                out.false_positive = is_catch;
            }
        }
        Surface::CardFidelity | Surface::SlotFidelity => {
            let expected_verdict = gt
                .expected_verdict
                .as_deref()
                .unwrap_or_default()
                .to_ascii_uppercase();
            out.primary_correct = verdict == expected_verdict;
            if expected_verdict == "EQUIVALENT"
                && matches!(verdict.as_str(), "STRONGER" | "WEAKENED" | "DIFFERENT")
            {
                out.false_positive = true;
            } else if matches!(
                expected_verdict.as_str(),
                "STRONGER" | "WEAKENED" | "DIFFERENT"
            ) && verdict == "EQUIVALENT"
            {
                out.false_negative = true;
            }
            if !gt.valid_anchor_sets.is_empty() {
                out.anchor_matched =
                    anchors_match_any_valid_set(input.notes, &gt.valid_anchor_sets)?;
            }
        }
        Surface::TriageS1 => {
            let expected_binary = gt
                .binary_label
                .as_deref()
                .unwrap_or_default()
                .to_ascii_lowercase();
            let has_witness = input.witness.is_some_and(|w| {
                let t = w.trim();
                !t.is_empty() && !t.eq_ignore_ascii_case("none") && !t.eq_ignore_ascii_case("n/a")
            });
            let is_f = verdict == "F";
            let is_survive = verdict == "SURVIVE";
            if expected_binary == "catch" {
                out.primary_correct = is_f && has_witness;
                out.false_negative = is_survive;
            } else {
                out.primary_correct = is_survive;
                out.false_positive = is_f;
            }
            if !gt.expected_subchecks.is_empty() {
                let mut matched_all = true;
                for (key, exp_val) in &gt.expected_subchecks {
                    let got = match key.as_str() {
                        "check_audit" => input.check_audit,
                        _ => None,
                    };
                    if !got.is_some_and(|g| g.eq_ignore_ascii_case(exp_val)) {
                        matched_all = false;
                        break;
                    }
                }
                out.subcheck_matched = Some(matched_all);
            }
        }
        Surface::TriageS2 | Surface::TriageS3 => {}
    }

    Ok(out)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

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
    fn card_referee_and_fidelity_scoring() {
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
        let flags = vec!["parse_retry".to_owned()];
        let s1 = score_trial(
            buggy,
            &ScoreInput {
                status: "ok",
                verdict: Some("FAIL"),
                notes: r#"[P:2] "choose disjoint open neighborhoods" — needs Hausdorff"#,
                witness: None,
                policy_flags: &flags,
                unanchored_quote: false,
                proof_audit: Some("FAIL"),
                check_audit: None,
                excerpt_coverage: None,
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
        let s2 = score_trial(
            fid,
            &ScoreInput {
                status: "ok",
                verdict: Some("WEAKENED"),
                notes: r#"[BEFORE:1] "finite group" vs [AFTER:1] "finite abelian group""#,
                witness: None,
                policy_flags: &[],
                unanchored_quote: false,
                proof_audit: None,
                check_audit: None,
                excerpt_coverage: None,
            },
        )
        .unwrap();
        assert!(s2.primary_correct);
        assert_eq!(s2.anchor_matched, Some(true));

        // Triage S1 scoring: F requires concrete witness; ABSTAIN on control is NOT a false positive.
        let t1_false = items
            .iter()
            .find(|it| it.id == "smoke-t1-false-euler-prime")
            .unwrap();
        let t1_true = items
            .iter()
            .find(|it| it.id == "smoke-t1-true-fermat-little")
            .unwrap();
        let f_ok = score_trial(
            t1_false,
            &ScoreInput {
                status: "ok",
                verdict: Some("F"),
                notes: "Composite at n=40",
                witness: Some("n = 40 gives 41^2"),
                policy_flags: &[],
                unanchored_quote: false,
                proof_audit: None,
                check_audit: None,
                excerpt_coverage: None,
            },
        )
        .unwrap();
        assert!(f_ok.primary_correct);
        assert!(!f_ok.false_negative);

        let f_no_witness = score_trial(
            t1_false,
            &ScoreInput {
                status: "ok",
                verdict: Some("F"),
                notes: "Guess",
                witness: Some("none"),
                policy_flags: &[],
                unanchored_quote: false,
                proof_audit: None,
                check_audit: None,
                excerpt_coverage: None,
            },
        )
        .unwrap();
        assert!(!f_no_witness.primary_correct);

        let ctrl_abstain = score_trial(
            t1_true,
            &ScoreInput {
                status: "ok",
                verdict: Some("ABSTAIN"),
                notes: "Cannot decide",
                witness: None,
                policy_flags: &[],
                unanchored_quote: false,
                proof_audit: None,
                check_audit: None,
                excerpt_coverage: None,
            },
        )
        .unwrap();
        assert!(ctrl_abstain.abstained);
        assert!(!ctrl_abstain.primary_correct);
        assert!(!ctrl_abstain.false_positive);

        let ctrl_fp = score_trial(
            t1_true,
            &ScoreInput {
                status: "ok",
                verdict: Some("F"),
                notes: "Bogus",
                witness: Some("p=2, a=2"),
                policy_flags: &[],
                unanchored_quote: false,
                proof_audit: None,
                check_audit: None,
                excerpt_coverage: None,
            },
        )
        .unwrap();
        assert!(ctrl_fp.false_positive);
        assert!(!ctrl_fp.primary_correct);
    }
}
