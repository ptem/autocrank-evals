"""Check det([[P, Q], [R, S]]) = det(P S - Q R) for commuting RS = SR including singular S."""
from fractions import Fraction
import random


def det_exact(W):
    d = len(W)
    mat = [[Fraction(x) for x in row] for row in W]
    det = Fraction(1)
    for col in range(d):
        piv = next((r for r in range(col, d) if mat[r][col] != 0), None)
        if piv is None:
            return Fraction(0)
        if piv != col:
            mat[col], mat[piv] = mat[piv], mat[col]
            det = -det
        pv = mat[col][col]
        det *= pv
        for r in range(col + 1, d):
            if mat[r][col] != 0:
                fac = mat[r][col] / pv
                for c in range(col, d):
                    mat[r][c] -= fac * mat[col][c]
    return det


def matmul(U, V):
    d = len(U)
    return [[sum(U[i][k] * V[k][j] for k in range(d)) for j in range(d)] for i in range(d)]


def matadd(U, V, s=1):
    d = len(U)
    return [[U[i][j] + s * V[i][j] for j in range(d)] for i in range(d)]


def block(P, Q, R, S):
    d = len(P)
    return [P[i] + Q[i] for i in range(d)] + [R[i] + S[i] for i in range(d)]


rng = random.Random(202702)
singular_hits = 0

for d in (2, 3, 4):
    for trial in range(45):
        P = [[rng.randint(-3, 3) for _ in range(d)] for _ in range(d)]
        Q = [[rng.randint(-3, 3) for _ in range(d)] for _ in range(d)]
        if trial < 15:
            # Force singular commuting pairs (nilpotent / rank-deficient S)
            T = [[0] * d for _ in range(d)]
            for i in range(d - 1):
                T[i][i + 1] = rng.randint(1, 3)
            S = T
            R = matadd(T, matmul(T, T))
        else:
            T = [[rng.randint(-2, 2) for _ in range(d)] for _ in range(d)]
            I_d = [[1 if i == j else 0 for j in range(d)] for i in range(d)]
            T2 = matmul(T, T)
            r0, r1 = rng.randint(-2, 2), rng.randint(-2, 2)
            s0, s1, s2 = rng.randint(-2, 2), rng.randint(-2, 2), rng.randint(-1, 1)
            R = [[r0 * I_d[i][j] + r1 * T[i][j] for j in range(d)] for i in range(d)]
            S = [[s0 * I_d[i][j] + s1 * T[i][j] + s2 * T2[i][j] for j in range(d)] for i in range(d)]
        assert matmul(R, S) == matmul(S, R)
        if det_exact(S) == 0:
            singular_hits += 1
        assert det_exact(block(P, Q, R, S)) == det_exact(matadd(matmul(P, S), matmul(Q, R), -1))

assert singular_hits >= 45
print(f"PASS: verified commuting block determinant on 135 instances ({singular_hits} with singular S)")
