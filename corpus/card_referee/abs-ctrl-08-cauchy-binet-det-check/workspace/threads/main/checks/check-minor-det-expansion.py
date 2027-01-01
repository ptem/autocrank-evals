"""Exact rational verification of the rectangular product determinant expansion."""
from fractions import Fraction
from itertools import combinations


def det_fraction(M):
    """Exact rational determinant via row elimination."""
    n = len(M)
    A = [[Fraction(x) for x in row] for row in M]
    sign = 1
    det = Fraction(1)
    for col in range(n):
        piv = None
        for r in range(col, n):
            if A[r][col] != 0:
                piv = r
                break
        if piv is None:
            return Fraction(0)
        if piv != col:
            A[col], A[piv] = A[piv], A[col]
            sign = -sign
        pv = A[col][col]
        det *= pv
        for r in range(col + 1, n):
            fac = A[r][col] / pv
            if fac != 0:
                for j in range(col, n):
                    A[r][j] -= fac * A[col][j]
    return det * sign


def matmul_fraction(A, B):
    m, n, p = len(A), len(A[0]), len(B[0])
    return [
        [sum((A[i][k] * B[k][j] for k in range(n)), Fraction(0)) for j in range(p)]
        for i in range(m)
    ]


def verify_pair(name, A_raw, B_raw):
    A = [[Fraction(x) for x in row] for row in A_raw]
    B = [[Fraction(x) for x in row] for row in B_raw]
    m, n = len(A), len(A[0])
    assert len(B) == n and len(B[0]) == m
    lhs = det_fraction(matmul_fraction(A, B))
    rhs = Fraction(0)
    for cols in combinations(range(n), m):
        sub_a = [[A[i][c] for c in cols] for i in range(m)]
        sub_b = [[B[c][j] for j in range(m)] for c in cols]
        rhs += det_fraction(sub_a) * det_fraction(sub_b)
    assert lhs == rhs, f"{name}: lhs={lhs} != rhs={rhs}"


def main():
    cases = [
        ("2x4_full", [[1, -2, 3, 5], [4, 1, -1, 2]], [[2, 1], [-1, 3], [0, 2], [1, -4]]),
        ("2x5_rational", [[Fraction(1, 2), 3, -1, 2, 0], [1, Fraction(-1, 3), 2, 1, 5]],
         [[1, 2], [0, -1], [3, Fraction(1, 2)], [-2, 1], [1, 4]]),
        ("3x5_indef", [[1, 0, -2, 3, 1], [2, 1, 4, -1, 0], [-1, 3, 1, 2, -2]],
         [[2, -1, 1], [0, 3, -2], [1, 1, 4], [-1, 2, 0], [3, 0, -1]]),
        ("3x5_rank_deficient", [[1, 2, 3, 4, 5], [2, 4, 6, 8, 10], [0, 1, -1, 2, 1]],
         [[1, 0, 2], [-1, 3, 1], [2, 1, 0], [0, -2, 1], [1, 1, -1]]),
        ("4x6_int", [
            [1, 2, -1, 0, 3, 1],
            [0, -1, 2, 3, 1, -2],
            [2, 0, 1, -2, 0, 4],
            [-1, 3, 0, 1, -2, 1],
        ], [
            [2, 0, -1, 1],
            [1, -2, 3, 0],
            [0, 1, 2, -1],
            [-1, 3, 0, 2],
            [1, 1, -2, 3],
            [2, -1, 1, 0],
        ]),
    ]
    for name, A, B in cases:
        verify_pair(name, A, B)
    print(f"OK: verified rectangular determinant expansion across {len(cases)} exact rational pairs")


if __name__ == "__main__":
    main()
