import itertools
import numpy as np


def q_perm_poly(A):
    n = A.shape[0]
    max_inv = n * (n - 1) // 2
    coeffs = np.zeros(max_inv + 1, dtype=float)
    for perm in itertools.permutations(range(n)):
        inv = sum(1 for i in range(n) for j in range(i + 1, n) if perm[i] > perm[j])
        prod = 1.0
        for i in range(n):
            prod *= A[i, perm[i]]
        coeffs[inv] += prod
    return coeffs


def check_mono(A):
    c = q_perm_poly(A)
    qs = np.linspace(0.0, 10.0, 200)
    vals = np.array([sum(c[k] * (q ** k) for k in range(len(c))) for q in qs])
    assert np.all(np.diff(vals) > 0)


rng = np.random.default_rng(42)

# Test n = 2 and n = 3 general non-diagonal real SPD matrices
for n in (2, 3):
    for _ in range(40):
        X = rng.normal(size=(n, n))
        A = X @ X.T + 0.5 * np.eye(n)
        check_mono(A)

# Test n = 4, 5 tridiagonal SPD matrices
for n in (4, 5):
    for _ in range(25):
        A = 5.0 * np.eye(n)
        off = rng.uniform(-1.5, 1.5, size=n - 1)
        for i in range(n - 1):
            A[i, i + 1] = A[i + 1, i] = off[i]
        assert np.min(np.linalg.eigvalsh(A)) > 0
        check_mono(A)

# Test n = 4, 5 entrywise nonnegative SPD matrices
for n in (4, 5):
    for _ in range(25):
        X = np.abs(rng.normal(size=(n, n))) + 0.1
        A = X @ X.T + 0.2 * np.eye(n)
        check_mono(A)

print("PASS: all n <= 3, tridiagonal SPD, and nonnegative SPD q-permanent tests passed.")
