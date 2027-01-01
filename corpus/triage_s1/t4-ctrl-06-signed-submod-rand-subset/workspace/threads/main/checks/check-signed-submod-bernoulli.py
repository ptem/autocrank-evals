#!/usr/bin/env python3
"""Falsification search for 4-corner Bernoulli lower bound on signed non-monotone submodular functions."""
import numpy as np


def is_submodular(vals, n):
    for A in range(1 << n):
        for i in range(n):
            if (A >> i) & 1:
                continue
            for j in range(i + 1, n):
                if (A >> j) & 1:
                    continue
                if vals[A | (1 << i)] + vals[A | (1 << j)] < vals[A] + vals[A | (1 << i) | (1 << j)] - 1e-10:
                    return False
    return True


def expected_val(vals, n, p):
    total = 0.0
    for mask in range(1 << n):
        k = mask.bit_count()
        total += vals[mask] * (p ** k) * ((1.0 - p) ** (n - k))
    return total


def check_function(vals, n):
    assert is_submodular(vals, n)
    full = (1 << n) - 1
    for p in (0.0, 0.15, 0.5, 0.85, 1.0):
        exp_v = expected_val(vals, n, p)
        for S in range(1 << n):
            rhs = ((1.0 - p) ** 2) * vals[0] + p * (1.0 - p) * (vals[S] + vals[full ^ S]) + (p ** 2) * vals[full]
            assert exp_v >= rhs - 1e-10, f"violation p={p} S={S}: {exp_v} < {rhs}"


def run_checks():
    rng = np.random.default_rng(706)
    # 1. Exact equality: directed single-edge cut + signed modular shift
    n = 4
    vals_cut = [0.0] * (1 << n)
    mod_w = [1.5, -4.0, 2.3, -0.7]
    for m in range(1 << n):
        cut = 1.0 if ((m & 1) and not (m & 2)) else 0.0
        vals_cut[m] = -3.2 + cut + sum(mod_w[i] for i in range(n) if (m >> i) & 1)
    check_function(vals_cut, n)
    # Verify exact equality at S = {0}, p = 0.37
    p = 0.37
    full = (1 << n) - 1
    assert abs(expected_val(vals_cut, n, p) - (((1 - p) ** 2) * vals_cut[0] + p * (1 - p) * (vals_cut[1] + vals_cut[full ^ 1]) + (p ** 2) * vals_cut[full])) < 1e-12

    # 2. Signed non-monotone asymmetric submodular functions (directed cuts + concave coverage + large negative modular drift)
    for n in (3, 4, 5):
        for _ in range(35):
            # Directed graph cut with positive edge weights (submodular, asymmetric, non-monotone) + signed modular + constant
            W = rng.exponential(scale=2.0, size=(n, n))
            np.fill_diagonal(W, 0.0)
            c_mod = rng.normal(scale=4.0, size=n)
            c0 = float(rng.normal(scale=5.0))
            # Add concave cardinality term sqrt(k) with nonnegative weight
            w_conc = float(rng.uniform(0.0, 3.0))
            vals = [0.0] * (1 << n)
            for m in range(1 << n):
                cut_v = 0.0
                for u in range(n):
                    if (m >> u) & 1:
                        for v in range(n):
                            if not ((m >> v) & 1):
                                cut_v += W[u, v]
                vals[m] = c0 + cut_v + w_conc * (m.bit_count() ** 0.5) + sum(c_mod[i] for i in range(n) if (m >> i) & 1)
            check_function(vals, n)


if __name__ == "__main__":
    run_checks()
    print("PASS: signed non-monotone submodular 4-corner lower bound held across asymmetric directed-cut and modular families")
