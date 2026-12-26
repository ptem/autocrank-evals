#!/usr/bin/env python3
"""Oracle for t1-dev-06-laplacian-complement-product-eq."""
import sys
import numpy as np


def lap_eigs(A):
    L = np.diag(A.sum(axis=1)) - A
    return np.linalg.eigvalsh(L)[::-1]


def check_witness(A, k):
    n = A.shape[0]
    if n < 4 or not (1 <= k <= (3 * n) // 4):
        return False
    if not np.allclose(A, A.T) or np.any(np.diag(A) != 0) or not np.all(np.isin(A, [0, 1])):
        return False
    Ac = (1.0 - np.eye(n)) - A
    mu_g = lap_eigs(A)
    mu_c = lap_eigs(Ac)
    eq = abs(mu_g[k - 1] * mu_c[k - 1] - n * (n - k)) < 1e-6
    has_univ = (A.sum(axis=1).max() >= n - 1 - 1e-9) or (Ac.sum(axis=1).max() >= n - 1 - 1e-9)
    return bool(eq and not has_univ)


def discover_counterexample():
    # Test complete bipartite graphs K_{a, b} for small a, b
    for a in range(2, 7):
        for b in range(a, 7):
            n = a + b
            A = np.zeros((n, n), dtype=float)
            A[:a, a:] = 1.0
            A[a:, :a] = 1.0
            for k in range(1, (3 * n) // 4 + 1):
                if check_witness(A, k):
                    return A, k
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A, k = discover_counterexample()
        assert check_witness(A, k)
        # Star graph has a universal vertex, so not a counterexample
        S = np.zeros((8, 8))
        S[0, 1:] = S[1:, 0] = 1.0
        assert not check_witness(S, 6)
        print("OK t1-dev-06", A.shape[0], k)
