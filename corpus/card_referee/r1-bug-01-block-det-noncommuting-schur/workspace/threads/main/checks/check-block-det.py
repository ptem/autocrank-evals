"""Check det([[A, B], [C, D]]) = det(A D - B C) across scalars and commuting matrix pairs."""
from fractions import Fraction
import random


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


def matmul(X, Y):
    n = len(X)
    return [[sum(X[i][k] * Y[k][j] for k in range(n)) for j in range(n)] for i in range(n)]


def matadd(X, Y, s=1):
    n = len(X)
    return [[X[i][j] + s * Y[i][j] for j in range(n)] for i in range(n)]


def block(A, B, C, D):
    n = len(A)
    return [A[i] + B[i] for i in range(n)] + [C[i] + D[i] for i in range(n)]


rng = random.Random(202701)
tested = 0

# 1. Scalar case n = 1
for _ in range(40):
    A = [[rng.randint(-5, 5)]]
    B = [[rng.randint(-5, 5)]]
    C = [[rng.randint(-5, 5)]]
    D = [[rng.choice([-4, -3, -2, -1, 1, 2, 3, 4])]]
    assert det_exact(block(A, B, C, D)) == det_exact(matadd(matmul(A, D), matmul(B, C), -1))
    tested += 1

# 2. n = 2, 3 with C, D polynomials in a common random matrix X (commuting family)
for n in (2, 3):
    for _ in range(40):
        A = [[rng.randint(-3, 3) for _ in range(n)] for _ in range(n)]
        B = [[rng.randint(-3, 3) for _ in range(n)] for _ in range(n)]
        X = [[rng.randint(-2, 2) for _ in range(n)] for _ in range(n)]
        I_n = [[1 if i == j else 0 for j in range(n)] for i in range(n)]
        X2 = matmul(X, X)
        c0, c1 = rng.randint(-2, 2), rng.randint(-2, 2)
        d0, d1, d2 = rng.randint(5, 9), rng.randint(-1, 1), rng.randint(-1, 1)
        C = [[c0 * I_n[i][j] + c1 * X[i][j] for j in range(n)] for i in range(n)]
        D = [[d0 * I_n[i][j] + d1 * X[i][j] + d2 * X2[i][j] for j in range(n)] for i in range(n)]
        if det_exact(D) == 0:
            continue
        assert det_exact(block(A, B, C, D)) == det_exact(matadd(matmul(A, D), matmul(B, C), -1))
        tested += 1

print(f"PASS: det(M) = det(AD - BC) verified on all {tested} tested instances")
