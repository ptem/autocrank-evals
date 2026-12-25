//! Exact small-sample statistical helpers for benchmark scoring and comparisons.
//!
//! Avoids CLT/Wald approximations on small item counts:
//! - Wilson score confidence intervals for binomial proportions.
//! - Exact two-sided McNemar test for paired binary outcomes.
//! - Paired percentile bootstrap CIs over item-level aggregated scores (never
//!   pooling k>1 repeated trials as independent observations).

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

pub const DEFAULT_Z_95: f64 = 1.959_963_984_540_054;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ProportionCi {
    pub k: usize,
    pub n: usize,
    pub rate: f64,
    pub lo: f64,
    pub hi: f64,
}

impl ProportionCi {
    #[must_use]
    pub fn format_pct(&self) -> String {
        if self.n == 0 {
            return "n/a (0/0)".to_owned();
        }
        format!(
            "{:.1}% ({}/{}, 95% CI [{:.1}%, {:.1}%])",
            100.0 * self.rate,
            self.k,
            self.n,
            100.0 * self.lo,
            100.0 * self.hi
        )
    }
}

#[must_use]
pub fn wilson_ci(k: usize, n: usize, z: f64) -> ProportionCi {
    if n == 0 {
        return ProportionCi {
            k: 0,
            n: 0,
            rate: 0.0,
            lo: 0.0,
            hi: 1.0,
        };
    }
    let nf = n as f64;
    let p = (k as f64) / nf;
    let z2 = z * z;
    let denom = 1.0 + z2 / nf;
    let center = (p + z2 / (2.0 * nf)) / denom;
    let half = (z * ((p * (1.0 - p) + z2 / (4.0 * nf)) / nf).sqrt()) / denom;
    ProportionCi {
        k,
        n,
        rate: p,
        lo: if k == 0 {
            0.0
        } else {
            (center - half).max(0.0)
        },
        hi: if k == n {
            1.0
        } else {
            (center + half).min(1.0)
        },
    }
}

/// Exact two-sided McNemar p-value for discordant counts (`b` = A-only, `c` = B-only).
///
/// Computes `min(1.0, 2 * P(X <= min(b, c)))` for `X ~ Binomial(b + c, 0.5)` via
/// log-space binomial probabilities so large discordant counts never overflow.
#[must_use]
pub fn mcnemar_exact(b: usize, c: usize) -> f64 {
    let m = b + c;
    if m == 0 {
        return 1.0;
    }
    let tail_k = b.min(c);
    let log2 = std::f64::consts::LN_2;
    let mut log_term = -(m as f64) * log2;
    let mut prob_sum = log_term.exp();
    for i in 1..=tail_k {
        log_term += ((m - i + 1) as f64).ln() - (i as f64).ln();
        prob_sum += log_term.exp();
    }
    (2.0 * prob_sum).min(1.0)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct BootstrapDeltaCi {
    pub n: usize,
    pub mean_a: f64,
    pub mean_b: f64,
    pub delta: f64,
    pub lo: f64,
    pub hi: f64,
}

impl BootstrapDeltaCi {
    #[must_use]
    pub fn format_pp(&self) -> String {
        if self.n == 0 {
            return "n/a (n=0)".to_owned();
        }
        format!(
            "{:+.1} pp (95% paired bootstrap CI [{:+.1}, {:+.1}] pp, n={})",
            100.0 * self.delta,
            100.0 * self.lo,
            100.0 * self.hi,
            self.n
        )
    }
}

/// Deterministic SplitMix64 PRNG so bootstrap CIs are reproducible across platforms.
struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn gen_index(&mut self, bound: usize) -> usize {
        // Rejection sampling for unbiased index selection in [0, bound).
        let bound_u64 = bound as u64;
        let threshold = u64::MAX - (u64::MAX % bound_u64);
        loop {
            let v = self.next_u64();
            if v < threshold {
                return (v % bound_u64) as usize;
            }
        }
    }
}

/// Paired percentile bootstrap CI for `mean(B) - mean(A)` across matched items.
pub fn paired_bootstrap_ci(
    scores_a: &[f64],
    scores_b: &[f64],
    num_resamples: usize,
    seed: u64,
) -> Result<BootstrapDeltaCi> {
    if scores_a.len() != scores_b.len() {
        bail!("paired_bootstrap_ci requires equal-length score vectors");
    }
    if num_resamples == 0 {
        bail!("paired_bootstrap_ci requires num_resamples > 0");
    }
    let n = scores_a.len();
    if n == 0 {
        return Ok(BootstrapDeltaCi {
            n: 0,
            mean_a: 0.0,
            mean_b: 0.0,
            delta: 0.0,
            lo: 0.0,
            hi: 0.0,
        });
    }

    let nf = n as f64;
    let mean_a = scores_a.iter().sum::<f64>() / nf;
    let mean_b = scores_b.iter().sum::<f64>() / nf;
    let diffs: Vec<f64> = scores_a
        .iter()
        .zip(scores_b.iter())
        .map(|(a, b)| b - a)
        .collect();
    let obs_delta = diffs.iter().sum::<f64>() / nf;

    let mut rng = SplitMix64::new(seed);
    let mut boot_deltas = Vec::with_capacity(num_resamples);
    for _ in 0..num_resamples {
        let mut s = 0.0;
        for _ in 0..n {
            s += diffs[rng.gen_index(n)];
        }
        boot_deltas.push(s / nf);
    }
    boot_deltas.sort_by(f64::total_cmp);

    let lo_idx = ((0.025 * (num_resamples as f64)) as usize).min(num_resamples - 1);
    let hi_idx = ((0.975 * (num_resamples as f64)) as usize).min(num_resamples - 1);
    Ok(BootstrapDeltaCi {
        n,
        mean_a,
        mean_b,
        delta: obs_delta,
        lo: boot_deltas[lo_idx],
        hi: boot_deltas[hi_idx],
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ItemTrialSummary {
    pub k: usize,
    pub hits: usize,
    pub mean: f64,
    pub strict: bool,
    pub majority: bool,
    pub pass_at_k: bool,
}

/// Aggregate `k` repeated trials for ONE item without pseudoreplication.
#[must_use]
pub fn summarize_item_trials(successes: &[bool]) -> ItemTrialSummary {
    let k = successes.len();
    let hits = successes.iter().filter(|&&x| x).count();
    if k == 0 {
        return ItemTrialSummary {
            k: 0,
            hits: 0,
            mean: 0.0,
            strict: false,
            majority: false,
            pass_at_k: false,
        };
    }
    ItemTrialSummary {
        k,
        hits,
        mean: (hits as f64) / (k as f64),
        strict: hits == k,
        majority: hits * 2 >= k,
        pass_at_k: hits >= 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wilson_ci_exact_boundaries() {
        let ci = wilson_ci(0, 20, DEFAULT_Z_95);
        assert_eq!(ci.rate, 0.0);
        assert!((ci.lo - 0.0).abs() < 1e-9);
        assert!((ci.hi - 0.1611).abs() < 1e-3);

        let ci_full = wilson_ci(10, 10, DEFAULT_Z_95);
        assert_eq!(ci_full.rate, 1.0);
        assert!(ci_full.lo < 1.0);
        assert_eq!(ci_full.hi, 1.0);
    }

    #[test]
    fn mcnemar_exact_values() {
        assert!((mcnemar_exact(6, 0) - 2.0 / 64.0).abs() < 1e-9);
        assert!((mcnemar_exact(5, 0) - 2.0 / 32.0).abs() < 1e-9);
        assert_eq!(mcnemar_exact(0, 0), 1.0);
        // Ensure large discordant counts do not overflow to NaN/Inf.
        let p_large = mcnemar_exact(600, 600);
        assert!(p_large.is_finite() && (0.0..=1.0).contains(&p_large));
    }

    #[test]
    fn paired_bootstrap_deterministic_and_item_level() {
        let a = [0.0, 0.0, 0.0, 1.0, 1.0, 0.0];
        let b = [1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
        let ci1 = paired_bootstrap_ci(&a, &b, 2000, 42).unwrap();
        let ci2 = paired_bootstrap_ci(&a, &b, 2000, 42).unwrap();
        assert_eq!(ci1, ci2);
        assert!(ci1.delta > 0.6);
        assert!(ci1.lo > 0.0);

        let agg = summarize_item_trials(&[true, false, true]);
        assert_eq!(agg.k, 3);
        assert_eq!(agg.hits, 2);
        assert!(!agg.strict);
        assert!(agg.majority);
        assert!(agg.pass_at_k);
    }
}
