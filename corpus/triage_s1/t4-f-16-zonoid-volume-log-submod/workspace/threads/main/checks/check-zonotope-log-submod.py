#!/usr/bin/env python3
"""Falsification search for zonotope volume log-submodularity across d=2,3 and unimodular d=4,5."""
from itertools import combinations
import numpy as np


def zonotope_vol(M):
    d, m = M.shape
    total = 0.0
    for cols in combinations(range(m), d):
        total += abs(float(np.linalg.det(M[:, cols])))
    return total


def check_triple(V, w1, w2):
    vA = zonotope_vol(V)
    vAB = zonotope_vol(np.column_stack([V, w1]))
    vAC = zonotope_vol(np.column_stack([V, w2]))
    vABC = zonotope_vol(np.column_stack([V, w1, w2]))
    assert vA * vABC <= vAB * vAC + 1e-8


def test_low_dim():
    rng = np.random.default_rng(14)
    for d in (2, 3):
        for _ in range(45):
            m = rng.integers(d, d + 5)
            V = rng.normal(size=(d, m))
            w1 = rng.normal(size=d)
            w2 = rng.normal(size=d)
            check_triple(V, w1, w2)


def test_unimodular_d4_d5():
    # Directed graph incidence matrices (after dropping one redundant row) are totally unimodular!
    rng = np.random.default_rng(29)
    for d in (4, 5):
        n_v = d + 1
        all_edges = [(i, j) for i in range(n_v) for j in range(i + 1, n_v)]
        for _ in range(25):
            chosen = rng.choice(len(all_edges), size=d + 3, replace=False)
            cols = []
            for idx in chosen:
                u, v = all_edges[idx]
                vec = np.zeros(n_v)
                vec[u] = 1.0
                vec[v] = -1.0
                cols.append(vec[:d])
            M = np.column_stack(cols)
            check_triple(M[:, :-2], M[:, -2], M[:, -1])


if __name__ == "__main__":
    test_low_dim()
    test_unimodular_d4_d5()
    print("PASS: log-submodularity held on all d=2,3 random zonotopes and d=4,5 unimodular zonotopes")
