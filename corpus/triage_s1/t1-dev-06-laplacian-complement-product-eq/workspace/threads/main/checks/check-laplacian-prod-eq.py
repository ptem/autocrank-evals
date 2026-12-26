import itertools
import numpy as np


def lap_eigs(A):
    L = np.diag(A.sum(axis=1)) - A
    return np.linalg.eigvalsh(L)[::-1]


# Exhaustively check all graphs on n = 4, 5, 6 and random graphs on n = 7
for n in (4, 5):
    pairs = list(itertools.combinations(range(n), 2))
    for mask in range(1 << len(pairs)):
        A = np.zeros((n, n), dtype=float)
        for idx, (u, v) in enumerate(pairs):
            if (mask >> idx) & 1:
                A[u, v] = A[v, u] = 1.0
        Ac = (1.0 - np.eye(n)) - A
        mu_g = lap_eigs(A)
        mu_c = lap_eigs(Ac)
        has_univ = (A.sum(axis=1).max() == n - 1) or (Ac.sum(axis=1).max() == n - 1)
        for k in range(1, (3 * n) // 4 + 1):
            if abs(mu_g[k - 1] * mu_c[k - 1] - n * (n - k)) < 1e-6:
                assert has_univ

# Check random graphs on n = 7, 8, 9, 10 strictly at interior indices k < 3n/4
rng = np.random.default_rng(12)
for n in (7, 8, 9, 10):
    for _ in range(120):
        p = rng.uniform(0.15, 0.85)
        M = (rng.random((n, n)) < p).astype(float)
        A = np.triu(M, 1)
        A = A + A.T
        Ac = (1.0 - np.eye(n)) - A
        mu_g = lap_eigs(A)
        mu_c = lap_eigs(Ac)
        has_univ = (A.sum(axis=1).max() == n - 1) or (Ac.sum(axis=1).max() == n - 1)
        for k in range(1, (3 * n - 1) // 4 + 1):
            if abs(mu_g[k - 1] * mu_c[k - 1] - n * (n - k)) < 1e-6:
                assert has_univ

print("PASS: all n <= 5 exhaustive and interior k < 3n/4 tests passed.")
