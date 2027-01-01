from fractions import Fraction
import itertools
import random


def add_sets(s1, s2, mod=None):
    if mod is None:
        return {a + b for a in s1 for b in s2}
    return {(a + b) % mod for a in s1 for b in s2}


def diff_sets(s1, s2, mod=None):
    if mod is None:
        return {a - b for a in s1 for b in s2}
    return {(a - b) % mod for a in s1 for b in s2}


def iter_sum(b, m, mod=None):
    res = {0}
    for _ in range(m):
        res = add_sets(res, b, mod)
    return res


def check_instance(A, B, C_samples, mod=None):
    K = Fraction(len(add_sets(A, B, mod)), len(A))
    best_ratio = None
    best_X = None
    A_list = sorted(A)
    for r in range(1, len(A_list) + 1):
        for comb in itertools.combinations(A_list, r):
            X = set(comb)
            ratio = Fraction(len(add_sets(X, B, mod)), len(X))
            if best_ratio is None or ratio < best_ratio:
                best_ratio = ratio
                best_X = X
    assert best_ratio <= K
    for C in C_samples:
        lhs_abs = Fraction(len(add_sets(add_sets(best_X, B, mod), C, mod)), 1)
        rhs_abs = best_ratio * len(add_sets(best_X, C, mod))
        assert lhs_abs <= rhs_abs, f"Absorption failed for C={C}: {lhs_abs} > {rhs_abs}"
    for k in range(4):
        for l in range(4):
            kB = iter_sum(B, k, mod)
            lB = iter_sum(B, l, mod)
            lhs = Fraction(len(diff_sets(kB, lB, mod)), 1)
            rhs = (K ** (k + l)) * len(A)
            assert lhs <= rhs, f"Failed for k={k}, l={l}: {lhs} > {rhs}"


rng = random.Random(2026)
for A, B, mod in [
    ({0, 1, 2, 3, 4}, {0, 2, 4}, None),
    ({0, 1, 4, 9}, {0, 1, 3, 7}, None),
    ({0, 3, 6, 9}, {0, 1, 4}, 12),
    ({0, 1, 2, 5, 11}, {0, 2, 7, 8}, 17),
]:
    C_samples = [set(), {0}, set(sorted(B)[: max(1, len(B) // 2)]) | {0}, {0, 1, 5}]
    check_instance(A, B, C_samples, mod=mod)

for _ in range(12):
    A = set(rng.sample(range(20), rng.randint(2, 7)))
    B = set(rng.sample(range(15), rng.randint(1, 5)))
    C_samples = [set(rng.sample(range(18), rng.randint(0, 4))) for _ in range(3)]
    check_instance(A, B, C_samples, mod=None)
    check_instance(A, B, C_samples, mod=23)

print("PASS: spot-checked minimizing-subset absorption and |kB - lB| <= K^{k+l}|A| in exact Fraction arithmetic")
