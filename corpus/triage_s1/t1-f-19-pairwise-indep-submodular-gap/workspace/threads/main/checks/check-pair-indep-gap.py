import numpy as np
from scipy.optimize import linprog


def solve_gap(f_vals, p):
    n = len(p)
    N = 1 << n
    c = -np.asarray(f_vals, dtype=float)
    # Equality constraints for D(p): sum mu = 1, sum_{i in S} mu_S = p_i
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
    assert res1.success
    f_plus = -res1.fun

    # Pairwise independence constraints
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
    assert res2.success
    f_pp = -res2.fun
    return f_plus, f_pp


rng = np.random.default_rng(14)

# Test n = 2, 3, 4 random coverage functions
for n in (2, 3, 4):
    for _ in range(25):
        U = 4
        sets = [set(np.where(rng.random(U) < 0.5)[0]) for _ in range(n)]
        f_vals = [len(set().union(*(sets[i] for i in range(n) if (s >> i) & 1))) if s else 0 for s in range(1 << n)]
        p = rng.uniform(0.1, 0.9, size=n)
        fp, fpp = solve_gap(f_vals, p)
        assert fp <= (4.0 / 3.0) * fpp + 1e-7

# Test n = 5 symmetric concave cardinality functions g(|S|)
for _ in range(20):
    inc = np.sort(rng.uniform(0.1, 2.0, size=5))[::-1]
    g = np.concatenate([[0.0], np.cumsum(inc)])
    f_vals = [float(g[s.bit_count()]) for s in range(1 << 5)]
    p = rng.uniform(0.1, 0.9, size=5)
    fp, fpp = solve_gap(f_vals, p)
    assert fp <= (4.0 / 3.0) * fpp + 1e-7

print("PASS: all n <= 4 coverage and n = 5 symmetric concave submodular gap tests passed.")
