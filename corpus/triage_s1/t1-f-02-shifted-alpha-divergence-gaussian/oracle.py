#!/usr/bin/env python3
"""Oracle for t1-f-02-shifted-alpha-divergence-gaussian."""
import math
import sys
import numpy as np


def dq_gauss_1d_exact(m, tau, q):
    # Direct formula: 1/(q-1) log \int p^q / r^{q-1}
    # p(y)^q / r(y)^{q-1} = tau^{-q} / sqrt(2pi) exp(-q(y-m)^2/(2tau^2) + (q-1)y^2/2)
    # A = q/tau^2 - (q-1) > 0
    A = q / (tau ** 2) - (q - 1.0)
    if A <= 0:
        return math.inf
    B = q * m / (tau ** 2)
    C = -q * m * m / (2.0 * tau ** 2)
    log_int = -q * math.log(tau) - 0.5 * math.log(A) + C + (B * B) / (2.0 * A)
    return log_int / (q - 1.0)


def orlicz_moment_affine(x, m, tau, w):
    # X ~ N(x, 1), Y = m + tau*(X - x), so X - Y ~ N(x - m, (1 - tau)^2)
    v = (1.0 - tau) ** 2
    denom = 1.0 - 2.0 * v / (w * w)
    if denom <= 0:
        return math.inf
    return math.exp(((x - m) ** 2) / (w * w * denom)) / math.sqrt(denom)


def check_witness(x, w, q, m, tau):
    if not (q > 1.0 and w > 0.0 and tau > 0.0):
        return False
    if orlicz_moment_affine(x, m, tau, w) > 2.0 + 1e-9:
        return False
    c_star = max(0.0, 1.0 - w * math.sqrt(math.log(2.0)) / abs(x)) if x != 0 else 0.0
    rhs = 0.5 * q * ((c_star * x) ** 2)
    lhs = dq_gauss_1d_exact(m, tau, q)
    return lhs < rhs - 1e-3


def discover_counterexample():
    x, w, q = 2.0, 1.0, 5.0
    for tau in np.linspace(0.4, 0.99, 200):
        v = (1.0 - tau) ** 2
        denom = 1.0 - 2.0 * v / (w * w)
        if denom <= 0:
            continue
        rhs_log = math.log(2.0 * math.sqrt(denom))
        if rhs_log <= 0:
            continue
        delta = math.sqrt(w * w * denom * rhs_log) * 0.999
        m = max(0.0, x - delta)
        if check_witness(x, w, q, m, float(tau)):
            return x, w, q, float(m), float(tau)
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        x, w, q, m, tau = discover_counterexample()
        assert check_witness(x, w, q, m, tau)
        # Pure mean shift (tau = 1) cannot beat itself
        assert not check_witness(2.0, 1.0, 5.0, 2.0 - math.sqrt(math.log(2.0)), 1.0)
        print("OK t1-f-02", dq_gauss_1d_exact(m, tau, q))
