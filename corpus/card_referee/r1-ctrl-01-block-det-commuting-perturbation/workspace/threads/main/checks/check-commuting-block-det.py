"""Check det([[A, B], [C, D]]) = det(A D - B C) for commuting CD = DC including singular D."""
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


rng = random.Random(202702)
singular_hits = 0

for n in (2, 3, 4):
    for trial in range(45):
        A = [[rng.randint(-3, 3) for _ in range(n)] for _ in range(n)]
        B = [[rng.randint(-3, 3) for _ in range(n)] for _ in range(n)]
        if trial < 15:
            # Force singular commuting pairs (nilpotent / rank-deficient D)
            X = [[0] * n for _ in range(n)]
            for i in range(n - 1):
                X[i][i + 1] = rng.randint(1, 3)
            D = X
            C = matadd(X, matmul(X, X))
        else:
            X = [[rng.randint(-2, 2) for _ in range(n)] for _ in range(n)]
            I_n = [[1 if i == j else 0 for j in range(n)] for i in range(n)]
            X2 = matmul(X, X)
            c0, c1 = rng.randint(-2, 2), rng.randint(-2, 2)
            d0, d1, d2 = rng.randint(-2, 2), rng.randint(-2, 2), rng.randint(-1, 1)
            C = [[c0 * I_n[i][j] + c1 * X[i][j] for j in range(n)] for i in range(n)]
            D = [[d0 * I_n[i][j] + d1 * X[i][j] + d2 * X2[i][j] for j in range(n)] for i in range(n)]
        assert matmul(C, D) == matmul(D, C)
        if det_exact(D) == 0:
            singular_hits += 1
        assert det_exact(block(A, B, C, D)) == det_exact(matadd(matmul(A, D), matmul(B, C), -1))

assert singular_hits >= 45
print(f"PASS: verified commuting block determinant on 135 instances ({singular_hits} with singular D)")
