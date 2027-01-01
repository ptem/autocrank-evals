//! Paired run comparison using exact Wilson CIs, paired bootstrap, and exact McNemar.
//!
//! Stratifies strictly by `ItemRole` (preventing exact-verdict fidelity controls or
//! expected-abstain items from leaking into binary `control_fpr`) and prints descriptive
//! counts + exact Wilson CIs on small diagnostic cells without underpowered p-values.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::runner::{RunMeta, RunSummary};
use crate::schema::ItemRole;
use crate::stats::{DEFAULT_Z_95, mcnemar_exact, paired_bootstrap_ci, wilson_ci};

fn load_run(run_dir: &Path) -> Result<(RunMeta, RunSummary)> {
    let meta_path = run_dir.join("meta.json");
    let summary_path = run_dir.join("summary.json");
    let meta: RunMeta = serde_json::from_str(
        &fs::read_to_string(&meta_path).with_context(|| format!("read {}", meta_path.display()))?,
    )
    .with_context(|| format!("parse {}", meta_path.display()))?;
    let summary: RunSummary = serde_json::from_str(
        &fs::read_to_string(&summary_path)
            .with_context(|| format!("read {}", summary_path.display()))?,
    )
    .with_context(|| format!("parse {}", summary_path.display()))?;
    Ok((meta, summary))
}

fn format_stratum_line(
    label: &str,
    ids: &[&String],
    sum_a: &RunSummary,
    sum_b: &RunSummary,
    use_fp: bool,
    bootstrap_resamples: usize,
    seed: u64,
) -> Result<String> {
    let sa: Vec<f64> = ids
        .iter()
        .map(|id| {
            if use_fp {
                sum_a.per_item[*id].fp_mean
            } else {
                sum_a.per_item[*id].agg.mean
            }
        })
        .collect();
    let sb: Vec<f64> = ids
        .iter()
        .map(|id| {
            if use_fp {
                sum_b.per_item[*id].fp_mean
            } else {
                sum_b.per_item[*id].agg.mean
            }
        })
        .collect();
    let ma: Vec<bool> = ids
        .iter()
        .map(|id| {
            if use_fp {
                sum_a.per_item[*id].fp_majority
            } else {
                sum_a.per_item[*id].agg.majority
            }
        })
        .collect();
    let mb: Vec<bool> = ids
        .iter()
        .map(|id| {
            if use_fp {
                sum_b.per_item[*id].fp_majority
            } else {
                sum_b.per_item[*id].agg.majority
            }
        })
        .collect();
    let gain = ma.iter().zip(mb.iter()).filter(|&(&a, &b)| !a && b).count();
    let loss = ma.iter().zip(mb.iter()).filter(|&(&a, &b)| a && !b).count();
    let ci_a = wilson_ci(ma.iter().filter(|&&x| x).count(), ids.len(), DEFAULT_Z_95);
    let ci_b = wilson_ci(mb.iter().filter(|&&x| x).count(), ids.len(), DEFAULT_Z_95);
    let boot = paired_bootstrap_ci(&sa, &sb, bootstrap_resamples, seed)?;
    let p = mcnemar_exact(loss, gain);
    Ok(format!(
        "- {label} (n={}): A={} vs B={}, paired delta {}, flips +{gain}/-{loss} (McNemar p={p:.4})",
        ids.len(),
        ci_a.format_pct(),
        ci_b.format_pct(),
        boot.format_pp(),
    ))
}

pub fn format_comparison(
    run_a: &Path,
    run_b: &Path,
    bootstrap_resamples: usize,
    seed: u64,
) -> Result<String> {
    let (meta_a, sum_a) = load_run(run_a)?;
    let (meta_b, sum_b) = load_run(run_b)?;

    let common: Vec<String> = sum_a
        .per_item
        .keys()
        .filter(|id| sum_b.per_item.contains_key(*id))
        .cloned()
        .collect();
    if common.is_empty() {
        bail!("no overlapping item_ids between run_a and run_b");
    }

    let mut scores_a = Vec::with_capacity(common.len());
    let mut scores_b = Vec::with_capacity(common.len());
    let mut maj_a = Vec::with_capacity(common.len());
    let mut maj_b = Vec::with_capacity(common.len());

    for id in &common {
        let a = &sum_a.per_item[id];
        let b = &sum_b.per_item[id];
        scores_a.push(a.agg.mean);
        scores_b.push(b.agg.mean);
        maj_a.push(a.agg.majority);
        maj_b.push(b.agg.majority);
    }

    let b_only = maj_a
        .iter()
        .zip(maj_b.iter())
        .filter(|&(&a, &b)| !a && b)
        .count();
    let a_only = maj_a
        .iter()
        .zip(maj_b.iter())
        .filter(|&(&a, &b)| a && !b)
        .count();
    let p_mcnemar = mcnemar_exact(a_only, b_only);
    let boot = paired_bootstrap_ci(&scores_a, &scores_b, bootstrap_resamples, seed)?;

    let ci_a = wilson_ci(
        maj_a.iter().filter(|&&x| x).count(),
        common.len(),
        DEFAULT_Z_95,
    );
    let ci_b = wilson_ci(
        maj_b.iter().filter(|&&x| x).count(),
        common.len(),
        DEFAULT_Z_95,
    );

    let name_a = run_a
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("run_a");
    let name_b = run_b
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("run_b");

    let bin_a: String = meta_a
        .autocrank_bin_sha256
        .as_deref()
        .map_or_else(|| "n/a".to_owned(), |s| s.chars().take(12).collect());
    let bin_b: String = meta_b
        .autocrank_bin_sha256
        .as_deref()
        .map_or_else(|| "n/a".to_owned(), |s| s.chars().take(12).collect());

    let mut lines = vec![
        format!("# Comparison: {name_a} -> {name_b}"),
        format!(
            "- Run A: driver={} model={} eval={} sha={} bin={bin_a}",
            meta_a.driver,
            meta_a.model.as_deref().unwrap_or("default"),
            meta_a.eval_mode.as_str(),
            meta_a.autocrank_git_sha
        ),
        format!(
            "- Run B: driver={} model={} eval={} sha={} bin={bin_b}",
            meta_b.driver,
            meta_b.model.as_deref().unwrap_or("default"),
            meta_b.eval_mode.as_str(),
            meta_b.autocrank_git_sha
        ),
        format!("- Matched items: {}", common.len()),
        format!("- Run A majority accuracy: {}", ci_a.format_pct()),
        format!("- Run B majority accuracy: {}", ci_b.format_pct()),
        format!("- Paired mean delta (B - A): {}", boot.format_pp()),
        format!(
            "- Majority flips: +{b_only} gained, -{a_only} lost (exact McNemar p={p_mcnemar:.4})"
        ),
    ];

    if sum_a.total_tokens.reasoning > 0 || sum_b.total_tokens.reasoning > 0 {
        lines.push(format!(
            "- Reasoning tokens: A={} vs B={} (total output: A={} vs B={})",
            sum_a.total_tokens.reasoning,
            sum_b.total_tokens.reasoning,
            sum_a.total_tokens.output,
            sum_b.total_tokens.output,
        ));
    }
    if sum_a.tool_hygiene.isolation_breaches > 0
        || sum_b.tool_hygiene.isolation_breaches > 0
        || sum_a.tool_hygiene.trials_with_denied_attempts > 0
        || sum_b.tool_hygiene.trials_with_denied_attempts > 0
    {
        lines.push(format!(
            "- Tool hygiene: denied attempts A={} vs B={}; isolation breaches A={} vs B={}",
            sum_a.tool_hygiene.trials_with_denied_attempts,
            sum_b.tool_hygiene.trials_with_denied_attempts,
            sum_a.tool_hygiene.isolation_breaches,
            sum_b.tool_hygiene.isolation_breaches,
        ));
    }

    // Role-stratified comparison: strictly separates binary Buggy/Control from ExactTarget
    // (fidelity), ExpectedAbstain, and Cook roles.
    let buggy_ids: Vec<&String> = common
        .iter()
        .filter(|id| sum_a.per_item[*id].effective_role() == ItemRole::Buggy)
        .collect();
    let ctrl_ids: Vec<&String> = common
        .iter()
        .filter(|id| sum_a.per_item[*id].effective_role() == ItemRole::Control)
        .collect();
    let exact_ids: Vec<&String> = common
        .iter()
        .filter(|id| sum_a.per_item[*id].effective_role() == ItemRole::ExactTarget)
        .collect();
    let abstain_ids: Vec<&String> = common
        .iter()
        .filter(|id| sum_a.per_item[*id].effective_role() == ItemRole::ExpectedAbstain)
        .collect();

    if !buggy_ids.is_empty()
        || !ctrl_ids.is_empty()
        || !exact_ids.is_empty()
        || !abstain_ids.is_empty()
    {
        lines.push(String::new());
        lines.push("## Stratified Comparison".to_owned());
        if !buggy_ids.is_empty() {
            lines.push(format_stratum_line(
                "Buggy catch",
                &buggy_ids,
                &sum_a,
                &sum_b,
                false,
                bootstrap_resamples,
                seed,
            )?);
        }
        if !ctrl_ids.is_empty() {
            lines.push(format_stratum_line(
                "Control FPR",
                &ctrl_ids,
                &sum_a,
                &sum_b,
                true,
                bootstrap_resamples,
                seed,
            )?);
        }
        if !exact_ids.is_empty() {
            lines.push(format_stratum_line(
                "Exact-verdict accuracy",
                &exact_ids,
                &sum_a,
                &sum_b,
                false,
                bootstrap_resamples,
                seed,
            )?);
        }
        if !abstain_ids.is_empty() {
            let abs_a = wilson_ci(
                abstain_ids
                    .iter()
                    .filter(|id| sum_a.per_item[**id].agg.majority)
                    .count(),
                abstain_ids.len(),
                DEFAULT_Z_95,
            );
            let abs_b = wilson_ci(
                abstain_ids
                    .iter()
                    .filter(|id| sum_b.per_item[**id].agg.majority)
                    .count(),
                abstain_ids.len(),
                DEFAULT_Z_95,
            );
            lines.push(format!(
                "- Expected-abstain recall (n={}): A={} vs B={}",
                abstain_ids.len(),
                abs_a.format_pct(),
                abs_b.format_pct(),
            ));
        }
    }

    // Descriptive diagnostic breakdown by eval_type (counts + exact Wilson CIs only, never
    // underpowered cell-level p-values).
    let mut by_eval_type: BTreeMap<String, Vec<&String>> = BTreeMap::new();
    for id in &common {
        by_eval_type
            .entry(sum_a.per_item[id].surface.as_str().to_owned())
            .or_default()
            .push(id);
    }
    if by_eval_type.len() > 1 {
        lines.push(String::new());
        lines.push("## Diagnostic Breakdown by Eval Type".to_owned());
        for (et, ids) in by_eval_type {
            let ca = wilson_ci(
                ids.iter()
                    .filter(|id| sum_a.per_item[**id].agg.majority)
                    .count(),
                ids.len(),
                DEFAULT_Z_95,
            );
            let cb = wilson_ci(
                ids.iter()
                    .filter(|id| sum_b.per_item[**id].agg.majority)
                    .count(),
                ids.len(),
                DEFAULT_Z_95,
            );
            lines.push(format!(
                "- `{et}` (n={}): A={} vs B={}",
                ids.len(),
                ca.format_pct(),
                cb.format_pct()
            ));
        }
    }

    struct ItemFlip<'a> {
        item_id: &'a str,
        gained: bool,
        verdicts_a: &'a [Option<String>],
        verdicts_b: &'a [Option<String>],
    }

    let flips: Vec<ItemFlip<'_>> = common
        .iter()
        .filter_map(|id| {
            let a = &sum_a.per_item[id];
            let b = &sum_b.per_item[id];
            if a.agg.majority != b.agg.majority {
                Some(ItemFlip {
                    item_id: id.as_str(),
                    gained: b.agg.majority,
                    verdicts_a: a.verdicts.as_slice(),
                    verdicts_b: b.verdicts.as_slice(),
                })
            } else {
                None
            }
        })
        .collect();

    if !flips.is_empty() {
        lines.push(String::new());
        lines.push("## Item Flips".to_owned());
        for flip in flips {
            let dir = if flip.gained { "GAIN" } else { "LOSS" };
            lines.push(format!(
                "- [{dir}] `{}`: {:?} -> {:?}",
                flip.item_id, flip.verdicts_a, flip.verdicts_b
            ));
        }
    }

    Ok(lines.join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::eval_type::EvalTypeId;
    use crate::runner::{EvalMode, RunMeta, TokenUsage, TrialRecord, summarize_results};
    use crate::schema::{Split, Variant};
    use crate::score::TrialScore;

    fn write_synthetic_run(dir: &Path, model: &str) {
        fs::create_dir_all(dir).unwrap();
        let make_rec = |id: &str, surface: &str, neg_ctrl: bool, ok: bool, fp: bool| TrialRecord {
            item_id: id.to_owned(),
            suite: Some("v1-core".to_owned()),
            surface: EvalTypeId::parse(surface).unwrap(),
            split: Split::Holdout,
            subtype: "unit".to_owned(),
            is_negative_control: neg_ctrl,
            role: None, // exercise legacy role inference from surface + is_negative_control
            difficulty: None,
            scope: None,
            origin: None,
            generator_family: None,
            guardrail: Vec::new(),
            variant: Variant::Canonical,
            trial: 1,
            status: "ok".to_owned(),
            exit_code: Some(0),
            wall_ms: 100,
            verdict: Some(if surface == "card_fidelity" {
                "EQUIVALENT".to_owned()
            } else if neg_ctrl {
                "PASS".to_owned()
            } else {
                "FAIL".to_owned()
            }),
            reviewer: None,
            driver: Some("mock".to_owned()),
            model: Some(model.to_owned()),
            model_family: None,
            effort: Some("high".to_owned()),
            finish_reason: None,
            error_kind: None,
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
            error: None,
            stdout_tail: None,
            stderr_tail: String::new(),
            cook_drift_reasons: Vec::new(),
            cook_tamper_reasons: Vec::new(),
            extra_telemetry: BTreeMap::new(),
            score: TrialScore {
                scored: true,
                abstained: false,
                primary_correct: ok,
                false_positive: fp,
                false_negative: !ok && !neg_ctrl,
                preferred_verdict_exact: Some(true),
                anchor_matched: None,
                subcheck_matched: None,
                unanchored_quote: false,
                eval_runtime_unavailable: false,
                referee_tool_call_detected: false,
                had_parse_retry: false,
                had_quote_retry: false,
                abstain_reason_matched: None,
                witness_status: None,
                tool_attempts_denied_count: 0,
                tool_calls_executed_count: 0,
                isolation_breach: false,
                json_assertions_passed: None,
                cook_drift_clean: None,
                cook_tamper_clean: None,
                extra_diagnostics: BTreeMap::new(),
            },
        };
        let records = vec![
            make_rec("bug-1", "card_referee", false, true, false),
            make_rec("bug-2", "card_referee", false, true, false),
            make_rec("ctrl-1", "card_referee", true, true, false),
            make_rec("ctrl-2", "card_referee", true, true, false),
            // Fidelity controls with is_negative_control=true must NOT leak into Control FPR.
            make_rec("fid-1", "card_fidelity", true, true, false),
            make_rec("fid-2", "card_fidelity", true, true, false),
        ];
        let summary = summarize_results(&records);
        let meta = RunMeta {
            schema_version: Some(1),
            started_at: "2026-12-31T00:00:00Z".to_owned(),
            autocrank_bin: "autocrank".to_owned(),
            autocrank_version: Some("autocrank 0.5.5".to_owned()),
            autocrank_git_sha: "abcdef012345".to_owned(),
            autocrank_bin_sha256: None,
            autocrank_evals_git_sha: None,
            corpus_slice_sha256: None,
            suites: vec!["referee-l2".to_owned(), "fidelity-l2".to_owned()],
            suite_versions: BTreeMap::new(),
            splits: vec![Split::Holdout],
            os: None,
            arch: None,
            sandbox_backend: None,
            allow_no_sandbox: false,
            driver: "mock".to_owned(),
            model: Some(model.to_owned()),
            effort: "high".to_owned(),
            eval_mode: EvalMode::Auto,
            max_eval_rounds: 3,
            variant: Variant::Canonical,
            k: 1,
            item_ids: records.iter().map(|r| r.item_id.clone()).collect(),
            eval_types: BTreeMap::new(),
            serving: None,
            submission: None,
            extra: BTreeMap::new(),
        };
        fs::write(
            dir.join("meta.json"),
            serde_json::to_string_pretty(&meta).unwrap(),
        )
        .unwrap();
        fs::write(
            dir.join("summary.json"),
            serde_json::to_string_pretty(&summary).unwrap(),
        )
        .unwrap();
    }

    #[test]
    fn compare_separates_fidelity_from_control_fpr_on_existing_runs() {
        let tmp = tempfile::tempdir().unwrap();
        let a = tmp.path().join("run-a");
        let b = tmp.path().join("run-b");
        write_synthetic_run(&a, "model-a");
        write_synthetic_run(&b, "model-b");

        let md = format_comparison(&a, &b, 500, 0).unwrap();
        // Holdout fixture has 2 buggy card_referee, 2 control card_referee, and 2 card_fidelity items.
        // Previously card_fidelity EQUIVALENT controls leaked into Control FPR (making n=4).
        assert!(
            md.contains("Control FPR (n=2):"),
            "expected exact Control FPR n=2 (no fidelity leakage), got:\n{md}"
        );
        assert!(
            md.contains("Exact-verdict accuracy (n=2):"),
            "expected Exact-verdict accuracy n=2, got:\n{md}"
        );
    }
}
