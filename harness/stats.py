"""Exact small-sample statistical helpers for benchmark scoring and comparisons.

Uses Python standard library only (no CLT/Wald approximations on small samples):
- Wilson score confidence intervals for binomial proportions.
- Exact two-sided McNemar test for paired binary outcomes.
- Paired percentile bootstrap CIs over item-level aggregated scores (never
  pooling k>1 repeated trials as independent samples).
"""

from __future__ import annotations

import math
import random
from dataclasses import dataclass


@dataclass(frozen=True)
class ProportionCI:
    k: int
    n: int
    rate: float
    lo: float
    hi: float

    def format_pct(self) -> str:
        if self.n == 0:
            return "n/a (0/0)"
        return f"{100.0 * self.rate:.1f}% ({self.k}/{self.n}, 95% CI [{100.0 * self.lo:.1f}%, {100.0 * self.hi:.1f}%])"


def wilson_ci(k: int, n: int, z: float = 1.959963984540054) -> ProportionCI:
    if n <= 0:
        return ProportionCI(k=0, n=0, rate=0.0, lo=0.0, hi=1.0)
    p = k / n
    z2 = z * z
    denom = 1.0 + z2 / n
    center = (p + z2 / (2.0 * n)) / denom
    half = (z * math.sqrt((p * (1.0 - p) + z2 / (4.0 * n)) / n)) / denom
    return ProportionCI(
        k=k,
        n=n,
        rate=p,
        lo=0.0 if k == 0 else max(0.0, center - half),
        hi=1.0 if k == n else min(1.0, center + half),
    )


def mcnemar_exact(b: int, c: int) -> float:
    """Exact two-sided McNemar p-value for discordant counts (b = A-only, c = B-only)."""
    m = b + c
    if m == 0:
        return 1.0
    tail_k = min(b, c)
    # Sum binomial tail P(X <= tail_k) for X ~ Binomial(m, 0.5)
    numer = sum(math.comb(m, i) for i in range(tail_k + 1))
    p_two_sided = 2.0 * (numer / (2**m))
    return min(1.0, p_two_sided)


@dataclass(frozen=True)
class BootstrapDeltaCI:
    n: int
    mean_a: float
    mean_b: float
    delta: float
    lo: float
    hi: float

    def format_pp(self) -> str:
        if self.n == 0:
            return "n/a (n=0)"
        return (
            f"{100.0 * self.delta:+.1f} pp "
            f"(95% paired bootstrap CI [{100.0 * self.lo:+.1f}, {100.0 * self.hi:+.1f}] pp, n={self.n})"
        )


def paired_bootstrap_ci(
    scores_a: list[float],
    scores_b: list[float],
    *,
    num_resamples: int = 10_000,
    seed: int = 0,
) -> BootstrapDeltaCI:
    """Paired percentile bootstrap CI for mean(B) - mean(A) across matched items."""
    if len(scores_a) != len(scores_b):
        raise ValueError("paired_bootstrap_ci requires equal-length score vectors")
    n = len(scores_a)
    if n == 0:
        return BootstrapDeltaCI(n=0, mean_a=0.0, mean_b=0.0, delta=0.0, lo=0.0, hi=0.0)

    mean_a = sum(scores_a) / n
    mean_b = sum(scores_b) / n
    diffs = [b - a for a, b in zip(scores_a, scores_b)]
    obs_delta = sum(diffs) / n

    rng = random.Random(seed)
    boot_deltas: list[float] = []
    for _ in range(num_resamples):
        s = 0.0
        for _ in range(n):
            s += diffs[rng.randrange(n)]
        boot_deltas.append(s / n)
    boot_deltas.sort()
    lo_idx = max(0, int(0.025 * num_resamples))
    hi_idx = min(num_resamples - 1, int(0.975 * num_resamples))
    return BootstrapDeltaCI(
        n=n,
        mean_a=mean_a,
        mean_b=mean_b,
        delta=obs_delta,
        lo=boot_deltas[lo_idx],
        hi=boot_deltas[hi_idx],
    )


def summarize_item_trials(successes: list[bool]) -> dict[str, float | bool | int]:
    """Aggregate k repeated trials for ONE item without pseudoreplication."""
    k = len(successes)
    hits = sum(1 for x in successes if x)
    if k == 0:
        return {"k": 0, "hits": 0, "mean": 0.0, "strict": False, "majority": False, "pass_at_k": False}
    return {
        "k": k,
        "hits": hits,
        "mean": hits / k,
        "strict": hits == k,
        "majority": hits * 2 >= k,
        "pass_at_k": hits >= 1,
    }
