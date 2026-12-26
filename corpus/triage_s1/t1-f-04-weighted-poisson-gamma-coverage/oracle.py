#!/usr/bin/env python3
"""Oracle for t1-f-04-weighted-poisson-gamma-coverage."""
import math
import sys
import numpy as np
from scipy.stats import gamma, poisson


def exact_upper_coverage_k2(w1, w2, lam1, lam2, alpha=0.05):
    wmax = max(w1, w2)
    mu = w1 * lam1 + w2 * lam2
    # Exact sum over k1, k2 covering > 1 - 1e-10 probability mass
    lo1 = max(0, int(lam1 - 8 * math.sqrt(lam1) - 10))
    hi1 = int(lam1 + 8 * math.sqrt(lam1) + 20)
    lo2 = max(0, int(lam2 - 8 * math.sqrt(lam2) - 10))
    hi2 = int(lam2 + 8 * math.sqrt(lam2) + 20)
    k1 = np.arange(lo1, hi1 + 1)
    k2 = np.arange(lo2, hi2 + 1)
    p1 = poisson.pmf(k1, lam1)
    p2 = poisson.pmf(k2, lam2)
    Y = w1 * k1[:, None] + w2 * k2[None, :]
    V = (w1 ** 2) * k1[:, None] + (w2 ** 2) * k2[None, :]
    a_u = ((Y + wmax) ** 2) / (V + wmax ** 2)
    s_u = (V + wmax ** 2) / (Y + wmax)
    # mu <= U iff gamma.cdf(mu, a=a_u, scale=s_u) <= 1 - alpha/2
    cdfs = gamma.cdf(mu, a=a_u, scale=s_u)
    ok_u = cdfs <= (1.0 - alpha / 2.0)
    P = np.outer(p1, p2)
    cov_u = float(np.sum(P[ok_u]))
    mass = float(np.sum(P))
    return cov_u, mass


def check_witness(w1, w2, lam1, lam2):
    if min(w1, w2, lam1, lam2) <= 0:
        return False
    cov_u, mass = exact_upper_coverage_k2(w1, w2, lam1, lam2)
    # Account conservatively for any tiny truncated tail mass
    return (cov_u + (1.0 - mass)) < 0.975 - 1e-3


def discover_counterexample():
    for w1 in (10.0, 50.0, 100.0):
        for lam1 in (2.0, 3.0, 3.5, 4.0):
            for lam2 in (200.0, 500.0, 1000.0):
                if check_witness(w1, 1.0, lam1, lam2):
                    return w1, 1.0, lam1, lam2
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        w1, w2, lam1, lam2 = discover_counterexample()
        assert check_witness(w1, w2, lam1, lam2)
        # Equal weights reduce to exact conservative Garwood interval
        assert not check_witness(1.0, 1.0, 3.5, 5.0)
        cov_u, mass = exact_upper_coverage_k2(w1, w2, lam1, lam2)
        print("OK t1-f-04", cov_u, mass)
