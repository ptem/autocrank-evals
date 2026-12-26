#!/usr/bin/env python3
"""Oracle for t1-f-19-pairwise-indep-submodular-gap."""
import sys
import numpy as np
from scipy.optimize import linprog, minimize


def solve_gap(f_vals, p):
    n = len(p)
    N = 1 << n
    c = -np.asarray(f_vals, dtype=float)
    A_m = np.zeros((1 + n, N))
    b_m = np.zeros(1 + n)
    A_m[0, :] = 1.0
    b_m[0] = 1.0
    for i in range(n):
        for s in range(N):
            if (s >> i) & 1:
                A_m[1 + i, s] = 1.0
        b_m[1 + i] = p[i]
    res1 = linprog(c, A_eq=A_m, b_eq=b_m, bounds=(0, 1), method="highs")
    pairs = [(i, j) for i in range(n) for j in range(i + 1, n)]
    A_p = np.zeros((1 + n + len(pairs), N))
    b_p = np.zeros(1 + n + len(pairs))
    A_p[: 1 + n, :] = A_m
    b_p[: 1 + n] = b_m
    for idx, (i, j) in enumerate(pairs):
        for s in range(N):
            if ((s >> i) & 1) and ((s >> j) & 1):
                A_p[1 + n + idx, s] = 1.0
        b_p[1 + n + idx] = p[i] * p[j]
    res2 = linprog(c, A_eq=A_p, b_eq=b_p, bounds=(0, 1), method="highs")
    if not (res1.success and res2.success):
        return 0.0, 1.0
    return float(-res1.fun), float(-res2.fun)


def is_monotone_submodular(f_vals, n):
    N = 1 << n
    if len(f_vals) != N or any(v < -1e-12 for v in f_vals):
        return False
    for s in range(N):
        for i in range(n):
            if not ((s >> i) & 1) and f_vals[s | (1 << i)] < f_vals[s] - 1e-12:
                return False
    for s in range(N):
        for t in range(s + 1, N):
            if f_vals[s | t] + f_vals[s & t] > f_vals[s] + f_vals[t] + 1e-12:
                return False
    return True


def check_witness(f_vals, p):
    n = len(p)
    if any(not (0.0 <= x <= 1.0) for x in p) or not is_monotone_submodular(f_vals, n):
        return False
    fp, fpp = solve_gap(f_vals, p)
    return fp > (4.0 / 3.0) * fpp + 1e-3


def discover_counterexample():
    rng = np.random.default_rng(29)
    # Generic coverage family on 4 elements with 4 size-2 subsets + 1 full subset, optimize marginals
    sets = [{0, 1}, {1, 2}, {2, 3}, {3, 0}, {0, 1, 2, 3}]
    n = 5
    f_vals = [len(set().union(*(sets[i] for i in range(n) if (s >> i) & 1))) if s else 0 for s in range(1 << n)]

    def obj(x):
        p = np.clip(x, 0.05, 0.95)
        fp, fpp = solve_gap(f_vals, p)
        return -fp / max(fpp, 1e-9)

    for _ in range(5):
        x0 = rng.uniform(0.2, 0.45, size=5)
        res = minimize(obj, x0, method="Nelder-Mead", options={"maxiter": 200})
        p = np.clip(res.x, 0.05, 0.95)
        if check_witness(f_vals, p):
            return f_vals, p.tolist()
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        f_vals, p = discover_counterexample()
        assert check_witness(f_vals, p)
        # Modular function always has ratio 1 <= 4/3
        mod = [float(s.bit_count()) for s in range(1 << 4)]
        assert not check_witness(mod, [0.3, 0.4, 0.5, 0.6])
        fp, fpp = solve_gap(f_vals, p)
        print("OK t1-f-19", fp / fpp)
