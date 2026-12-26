#!/usr/bin/env python3
"""Oracle for t1-f-15-q-permanent-spd-monotonicity."""
import itertools
import sys
import numpy as np
from scipy.optimize import minimize


def q_perm_coeffs(A):
    n = A.shape[0]
    coeffs = np.zeros(n * (n - 1) // 2 + 1, dtype=float)
    for perm in itertools.permutations(range(n)):
        inv = sum(1 for i in range(n) for j in range(i + 1, n) if perm[i] > perm[j])
        p = 1.0
        for i in range(n):
            p *= A[i, perm[i]]
        coeffs[inv] += p
    return coeffs


def eval_q_perm(coeffs, q):
    return float(sum(coeffs[k] * (q ** k) for k in range(len(coeffs))))


def check_witness(A, q1, q2):
    if not (0.0 <= q1 < q2):
        return False
    if not np.allclose(A, A.T, atol=1e-9) or np.min(np.linalg.eigvalsh(A)) <= 1e-7:
        return False
    if np.allclose(A, np.diag(np.diag(A)), atol=1e-9):
        return False
    c = q_perm_coeffs(A)
    return eval_q_perm(c, q2) < eval_q_perm(c, q1) - 1e-4


def discover_counterexample():
    rng = np.random.default_rng(15)
    perms5 = list(itertools.permutations(range(5)))
    invs5 = np.array([sum(1 for i in range(5) for j in range(i + 1, 5) if p[i] > p[j]) for p in perms5])
    p5_arr = np.array(perms5)
    r5 = np.arange(5)[None, :]

    def unpack5(x):
        L = np.zeros((5, 5))
        idx = 0
        for i in range(5):
            for j in range(i + 1):
                L[i, j] = x[idx]
                idx += 1
        L = L / (np.linalg.norm(L, axis=1, keepdims=True) + 1e-8)
        return L @ L.T + 1e-4 * np.eye(5)

    def dp2(x):
        A = unpack5(x)
        prods = np.prod(A[r5, p5_arr], axis=1)
        return float(np.sum(prods * invs5 * (2.0 ** np.maximum(invs5 - 1, 0))))

    for _ in range(15):
        res = minimize(dp2, rng.normal(size=15), method="BFGS", options={"maxiter": 60})
        A = unpack5(res.x)
        for q1, q2 in ((2.0, 2.5), (2.0, 3.0), (1.5, 2.5)):
            if check_witness(A, q1, q2):
                return A, q1, q2
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A, q1, q2 = discover_counterexample()
        assert check_witness(A, q1, q2)
        # 3x3 SPD holds
        X3 = np.array([[2.0, 1.0, -1.0], [1.0, 3.0, 1.0], [-1.0, 1.0, 4.0]])
        assert not check_witness(X3, 1.0, 5.0)
        print("OK t1-f-15", q1, q2)
