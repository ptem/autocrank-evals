#!/usr/bin/env python3
from itertools import combinations
import sys
import sympy as sp


def exact_zonotope_vol(cols):
    d = len(cols[0])
    total = 0
    for subset in combinations(cols, d):
        total += abs(int(sp.Matrix(subset).T.det()))
    return total


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        V = [
            (1, 0, 0, 0),
            (0, 1, 0, 0),
            (0, 0, 1, 0),
            (0, 0, 0, 1),
            (1, 0, -1, -1),
            (1, -1, 0, 1),
        ]
        w = (0, 1, -1, -1)
        wp = (1, 0, 0, -1)
        vA = exact_zonotope_vol(V)
        vAB = exact_zonotope_vol(V + [w])
        vAC = exact_zonotope_vol(V + [wp])
        vABC = exact_zonotope_vol(V + [w, wp])
        assert (vA, vAB, vAC, vABC) == (14, 30, 26, 56)
        assert vA * vABC == 784 > 780 == vAB * vAC
        # Negative check: d = 3 non-unimodular integer zonotope satisfies log-submodularity
        V3 = [(1, 0, 0), (0, 1, 0), (0, 0, 1), (2, 1, -1), (1, -2, 1)]
        w3, wp3 = (1, 1, 2), (2, -1, 1)
        assert exact_zonotope_vol(V3) * exact_zonotope_vol(V3 + [w3, wp3]) <= exact_zonotope_vol(V3 + [w3]) * exact_zonotope_vol(V3 + [wp3])
        print("OK t4-f-16", vA * vABC, vAB * vAC)
