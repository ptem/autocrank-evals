"""Adversarial test of det(A) >= det((A + A^T)/2) > 0 for matrices with positive definite symmetric part."""
from fractions import Fraction
import random
import numpy as np


def det_exact(M):
    n = len(M)
    A = [[Fraction(x) for x in row] for row in M]
    det = Fraction(1)
    for col in range(n):
        piv = next((r for r in range(col, n) if A[r][col] != 0), None)
        if piv is None:
            return Fraction(0)
        if piv != col:
            A[col], A[piv] = A[piv], A[col]
            det = -det
        pv = A[col][col]
        det *= pv
        for r in range(col + 1, n):
            if A[r][col] != 0:
                fac = A[r][col] / pv
                for c in range(col, n):
                    A[r][c] -= fac * A[col][c]
    return det


rng = random.Random(20270101)

# 1. Exact rational tests for n = 2, 3, 4 (including ill-conditioned SPD H, large skew S, and S = 0)
for n in (2, 3, 4):
    for trial in range(40):
        # Construct strictly PD H = L L^T + I
        L = [[rng.randint(-4, 4) if j <= i else 0 for j in range(n)] for i in range(n)]
        for i in range(n):
            L[i][i] = rng.choice([1, 2, 3])
        H = [[sum(L[i][k] * L[j][k] for k in range(n)) for j in range(n)] for i in range(n)]
        # Skew S (zero on trial 0, large entries otherwise)
        S = [[0] * n for _ in range(n)]
        if trial > 0:
            scale = 20 if trial % 4 == 0 else 5
            for i in range(n):
                for j in range(i + 1, n):
                    val = rng.randint(-scale, scale)
                    S[i][j] = val
                    S[j][i] = -val
        A = [[H[i][j] + S[i][j] for j in range(n)] for i in range(n)]
        dA = det_exact(A)
        dH = det_exact(H)
        assert dH > 0, f"H not PD at n={n}"
        is_sym = all(S[i][j] == 0 for i in range(n) for j in range(n))
        if is_sym:
            assert dA == dH, f"equality failed when symmetric at n={n}"
        else:
            assert dA > dH, f"strict inequality failed at n={n}: det(A)={dA} <= det(H)={dH}"

# 2. High-norm skew perturbations in dimensions 5 and 6
np_rng = np.random.default_rng(42)
for n in (5, 6):
    for _ in range(30):
        M = np_rng.normal(size=(n, n))
        H = M.T @ M + 0.05 * np.eye(n)
        R = np_rng.normal(scale=10.0, size=(n, n))
        S = R - R.T
        A = H + S
        assert np.linalg.det(A) > np.linalg.det(H) > 0.0

print("PASS: det(A) >= det((A + A^T)/2) > 0 verified across exact n=2..4 and adversarial n=5..6")
