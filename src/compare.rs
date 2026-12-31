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

    #[test]
    fn compare_separates_fidelity_from_control_fpr_on_existing_runs() {
        let runs = Path::new(env!("CARGO_MANIFEST_DIR")).join("runs");
        let a = runs.join("holdout-baseline-a");
        let b = runs.join("holdout-baseline-b");
        if a.is_dir() && b.is_dir() {
            let md = format_comparison(&a, &b, 500, 0).unwrap();
            // Holdout has 20 buggy card_referee, 20 control card_referee, and 8 card_fidelity items.
            // Previously card_fidelity EQUIVALENT controls leaked into Control FPR (making n=22).
            assert!(
                md.contains("Control FPR (n=20):"),
                "expected exact Control FPR n=20 (no fidelity leakage), got:\n{md}"
            );
            assert!(
                md.contains("Exact-verdict accuracy (n=8):"),
                "expected Exact-verdict accuracy n=8, got:\n{md}"
            );
        }
    }
}
