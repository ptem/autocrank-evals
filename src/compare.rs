//! Paired run comparison using exact Wilson CIs, paired bootstrap, and exact McNemar.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

use crate::runner::{RunMeta, RunSummary};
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

    let bin_a = meta_a
        .autocrank_bin_sha256
        .as_deref()
        .map_or("n/a", |s| &s[..12.min(s.len())]);
    let bin_b = meta_b
        .autocrank_bin_sha256
        .as_deref()
        .map_or("n/a", |s| &s[..12.min(s.len())]);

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

    // Stratified comparison for binary surfaces (buggy catch vs control FPR) so catch gains
    // cannot mask false-positive regressions on negative controls.
    let buggy_ids: Vec<&String> = common
        .iter()
        .filter(|id| !sum_a.per_item[*id].is_negative_control)
        .collect();
    let ctrl_ids: Vec<&String> = common
        .iter()
        .filter(|id| sum_a.per_item[*id].is_negative_control)
        .collect();
    if !buggy_ids.is_empty() && !ctrl_ids.is_empty() {
        let b_sa: Vec<f64> = buggy_ids
            .iter()
            .map(|id| sum_a.per_item[*id].agg.mean)
            .collect();
        let b_sb: Vec<f64> = buggy_ids
            .iter()
            .map(|id| sum_b.per_item[*id].agg.mean)
            .collect();
        let b_ma: Vec<bool> = buggy_ids
            .iter()
            .map(|id| sum_a.per_item[*id].agg.majority)
            .collect();
        let b_mb: Vec<bool> = buggy_ids
            .iter()
            .map(|id| sum_b.per_item[*id].agg.majority)
            .collect();
        let b_gain = b_ma
            .iter()
            .zip(b_mb.iter())
            .filter(|&(&a, &b)| !a && b)
            .count();
        let b_loss = b_ma
            .iter()
            .zip(b_mb.iter())
            .filter(|&(&a, &b)| a && !b)
            .count();
        let b_ci_a = wilson_ci(
            b_ma.iter().filter(|&&x| x).count(),
            buggy_ids.len(),
            DEFAULT_Z_95,
        );
        let b_ci_b = wilson_ci(
            b_mb.iter().filter(|&&x| x).count(),
            buggy_ids.len(),
            DEFAULT_Z_95,
        );
        let b_boot = paired_bootstrap_ci(&b_sa, &b_sb, bootstrap_resamples, seed)?;
        let b_p = mcnemar_exact(b_loss, b_gain);

        let c_sa: Vec<f64> = ctrl_ids
            .iter()
            .map(|id| sum_a.per_item[*id].fp_mean)
            .collect();
        let c_sb: Vec<f64> = ctrl_ids
            .iter()
            .map(|id| sum_b.per_item[*id].fp_mean)
            .collect();
        let c_ma: Vec<bool> = ctrl_ids
            .iter()
            .map(|id| sum_a.per_item[*id].fp_majority)
            .collect();
        let c_mb: Vec<bool> = ctrl_ids
            .iter()
            .map(|id| sum_b.per_item[*id].fp_majority)
            .collect();
        let c_up = c_ma
            .iter()
            .zip(c_mb.iter())
            .filter(|&(&a, &b)| !a && b)
            .count();
        let c_dn = c_ma
            .iter()
            .zip(c_mb.iter())
            .filter(|&(&a, &b)| a && !b)
            .count();
        let c_ci_a = wilson_ci(
            c_ma.iter().filter(|&&x| x).count(),
            ctrl_ids.len(),
            DEFAULT_Z_95,
        );
        let c_ci_b = wilson_ci(
            c_mb.iter().filter(|&&x| x).count(),
            ctrl_ids.len(),
            DEFAULT_Z_95,
        );
        let c_boot = paired_bootstrap_ci(&c_sa, &c_sb, bootstrap_resamples, seed)?;
        let c_p = mcnemar_exact(c_dn, c_up);

        lines.push(String::new());
        lines.push("## Stratified Comparison".to_owned());
        lines.push(format!(
            "- Buggy catch (n={}): A={} vs B={}, paired delta {}, flips +{b_gain}/-{b_loss} (McNemar p={b_p:.4})",
            buggy_ids.len(),
            b_ci_a.format_pct(),
            b_ci_b.format_pct(),
            b_boot.format_pp(),
        ));
        lines.push(format!(
            "- Control FPR (n={}): A={} vs B={}, paired delta {}, flips +{c_up}/-{c_dn} (McNemar p={c_p:.4})",
            ctrl_ids.len(),
            c_ci_a.format_pct(),
            c_ci_b.format_pct(),
            c_boot.format_pp(),
        ));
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
