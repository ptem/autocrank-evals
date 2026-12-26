#!/usr/bin/env python3
"""Oracle for t1-f-16-psd-permanent-submatrix-expansion."""
import itertools
import sys
import numpy as np
from scipy.optimize import minimize

PERMS4 = list(itertools.permutations(range(4)))
PERMS3 = list(itertools.permutations(range(3)))


def perm_small(M):
    n = M.shape[0]
    if n == 0:
        return 1.0
    if n == 2:
        return float((M[0, 0] * M[1, 1] + M[0, 1] * M[1, 0]).real)
    perms = PERMS3 if n == 3 else (PERMS4 if n == 4 else list(itertools.permutations(range(n))))
    tot = 0.0 + 0j
    for p in perms:
        pr = 1.0 + 0j
        for i in range(n):
            pr *= M[i, p[i]]
        tot += pr
    return float(tot.real)


def lhs_rhs(A):
    n = A.shape[0]
    t1 = float(A[0, 0].real) * perm_small(A[1:, 1:])
    t2 = 0.0
    for k in range(1, n):
        idx = [i for i in range(1, n) if i != k]
        t2 += float(abs(A[0, k]) ** 2) * perm_small(A[np.ix_(idx, idx)])
    return t1 * t1 + t2 * t2, perm_small(A) ** 2


def check_witness(A):
    if A.shape[0] < 2 or not np.allclose(A, A.conj().T, atol=1e-9):
        return False
    if np.min(np.linalg.eigvalsh(A)) < -1e-9:
        return False
    lhs, rhs = lhs_rhs(A)
    return lhs > rhs * (1.0 + 1e-4) + 1e-9


def discover_counterexample():
    rng = np.random.default_rng(13)
    # Generic BFGS over 4x3 complex Gram factors X (A = X X^*)
    for _ in range(12):
        x0 = rng.normal(size=24)
        def obj(v):
            X = v[:12].reshape(4, 3) + 1j * v[12:].reshape(4, 3)
            A = X @ X.conj().T
            d = np.sqrt(np.maximum(np.diag(A).real, 1e-12))
            A = A / np.outer(d, d)
            lhs, rhs = lhs_rhs(A)
            return rhs / max(lhs, 1e-12)
        res = minimize(obj, x0, method="BFGS", options={"maxiter": 80})
        v = res.x
        X = v[:12].reshape(4, 3) + 1j * v[12:].reshape(4, 3)
        A = X @ X.conj().T
        if check_witness(A):
            return A
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A = discover_counterexample()
        assert check_witness(A)
        # Real 4x4 PSD holds
        Xr = np.array([[1,2,0,1],[0,1,2,1],[1,0,1,2],[2,1,0,1]], float)
        assert not check_witness(Xr @ Xr.T)
        print("OK t1-f-16", lhs_rhs(A))
