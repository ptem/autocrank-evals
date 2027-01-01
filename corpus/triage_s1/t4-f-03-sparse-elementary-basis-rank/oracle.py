#!/usr/bin/env python3
from itertools import combinations
import sys
import sympy as sp


def submatrix_rank(A, cols):
    if not cols:
        return 0
    return A[:, sorted(cols)].rank()


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A = sp.Matrix([
            [0, 0, 0, 1, 1, 1],
            [0, 1, 1, 0, 0, -1],
            [1, 0, -1, 0, -1, 0],
            [1, 2, 3, 5, 7, 11],
        ])
        X = sp.Matrix([
            [0, 0, 0, 1, 1, 1],
            [0, 1, 1, 0, 0, -1],
            [1, 0, -1, 0, -1, 0],
            [1, 1, 0, 1, 0, 0],
        ])
        m, n = A.shape
        assert A.rank() == 4 and n == m + 2
        # No zero columns
        for j in range(n):
            assert any(A[i, j] != 0 for i in range(m))
        # Each row of X is in rowspace(A) and is elementary
        assert X.row(3) == X.row(0) + X.row(1) + X.row(2)
        assert X.rank() == 3
        zero_sets = []
        for s in range(m):
            row = X.row(s)
            assert sp.Matrix.vstack(A, row).rank() == m
            J = {j for j in range(n) if row[j] == 0}
            assert submatrix_rank(A, J) == m - 1
            for extra in set(range(n)) - J:
                assert submatrix_rank(A, J | {extra}) == m
            zero_sets.append(J)
        # All 15 nonempty subsets P satisfy rank(A[:, cap_{s in P} J_s]) <= m - |P|
        for r in range(1, m + 1):
            for P in combinations(range(m), r):
                inter = set.intersection(*(zero_sets[s] for s in P))
                assert submatrix_rank(A, inter) <= m - r
        # Negative check: for m = 3, n = 5, 3 linearly dependent hyperplanes fail the criterion
        A3 = sp.Matrix([[1, 0, 0, 1, 1], [0, 1, 0, 1, 2], [0, 0, 1, 1, 3]])
        r1 = A3.row(0)
        r2 = A3.row(1)
        r3 = r1 + r2
        zs3 = [{j for j in range(5) if r[j] == 0} for r in (r1, r2, r3)]
        # J1={1,2}, J2={0,2}, J3={2} -> intersection {2} has rank 1 > 3 - 3 = 0
        assert submatrix_rank(A3, set.intersection(*zs3)) > 0
        print("OK t4-f-03", X.rank(), m)
