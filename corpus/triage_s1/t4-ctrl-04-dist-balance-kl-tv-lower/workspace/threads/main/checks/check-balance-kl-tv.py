#!/usr/bin/env python3
"""Falsification search for D(P || Q) >= phi(pi_Q) * V(P, Q)^2 on finite distributions."""
import math
import numpy as np


def phi(t):
    if abs(t - 0.5) < 1e-15:
        return 2.0
    return math.log((1.0 - t) / t) / (1.0 - 2.0 * t)


def pi_balance(q):
    m = len(q)
    best = 0.0
    best_mask = 0
    for mask in range(1, (1 << m) - 1):
        s = sum(q[i] for i in range(m) if (mask >> i) & 1)
        val = min(s, 1.0 - s)
        if val > best:
            best = val
            best_mask = mask
    return best, best_mask


def kl_and_tv(p, q):
    kl = sum(pi * math.log(pi / qi) for pi, qi in zip(p, q) if pi > 0.0)
    tv = 0.5 * sum(abs(pi - qi) for pi, qi in zip(p, q))
    return kl, tv


def run_checks():
    rng = np.random.default_rng(704)
    # 1. Exact equality verification on skewed and odd-support Q
    for q in ([0.8, 0.1, 0.1], [0.4, 0.35, 0.25], [0.97, 0.01, 0.01, 0.01], [0.55, 0.2, 0.15, 0.06, 0.04]):
        pi_q, mask = pi_balance(q)
        s = sum(q[i] for i in range(len(q)) if (mask >> i) & 1)
        if s > 0.5:
            mask = ((1 << len(q)) - 1) ^ mask
        # Flip weights between A* (mass pi_q) and complement (mass 1 - pi_q)
        p_ext = [
            ((1.0 - pi_q) / pi_q) * q[i] if ((mask >> i) & 1) else (pi_q / (1.0 - pi_q)) * q[i]
            for i in range(len(q))
        ]
        kl, tv = kl_and_tv(p_ext, q)
        rhs = phi(pi_q) * tv * tv
        assert abs(kl - rhs) < 1e-12

    # 2. Boundary point masses and Dirichlet samples across m = 2..6
    for m in (2, 3, 4, 5, 6):
        for alpha in (0.1, 0.5, 2.0):
            for _ in range(25):
                q = rng.dirichlet(np.full(m, alpha))
                q = np.maximum(q, 1e-6)
                q /= np.sum(q)
                pi_q, _ = pi_balance(q)
                c_q = phi(pi_q)
                # Test point masses P = e_i
                for i in range(m):
                    p = np.zeros(m)
                    p[i] = 1.0
                    kl, tv = kl_and_tv(p, q)
                    assert kl >= c_q * tv * tv - 1e-11
                # Test random P including sparse/boundary supports
                for _ in range(15):
                    p = rng.dirichlet(np.full(m, 0.3))
                    kl, tv = kl_and_tv(p, q)
                    assert kl >= c_q * tv * tv - 1e-11


if __name__ == "__main__":
    run_checks()
    print("PASS: exact flipped-distribution equality and random/boundary stress tests held")
