#!/usr/bin/env python3
"""Falsification search for lambda_1(G)^2 + lambda_2(G)^2 <= m on triangle-free graphs (n >= 3)."""
import random
import numpy as np


def check_tf_adj(A):
    assert A.shape[0] >= 3 and int(round(float(np.trace(A @ A @ A)))) == 0
    m = int(round(float(np.sum(A)))) // 2
    eigs = np.linalg.eigvalsh(A)
    lhs = float(eigs[-1] ** 2 + eigs[-2] ** 2)
    assert lhs <= m + 1e-10, f"violation: {lhs} > {m}"
    return lhs, m


def blowup(A_base, weights):
    offs = np.cumsum([0] + list(weights))
    B = np.zeros((int(offs[-1]), int(offs[-1])), dtype=float)
    for i in range(A_base.shape[0]):
        for j in range(A_base.shape[0]):
            if A_base[i, j] > 0:
                B[offs[i] : offs[i + 1], offs[j] : offs[j + 1]] = 1.0
    return B


def cycle_adj(k):
    M = np.zeros((k, k))
    for i in range(k):
        M[i, (i + 1) % k] = M[(i + 1) % k, i] = 1.0
    return M


def run_checks():
    # 1. Exhaustive check over all triangle-free graphs on n = 3, 4, 5
    for n in (3, 4, 5):
        pairs = [(i, j) for i in range(n) for j in range(i + 1, n)]
        for mask in range(1 << len(pairs)):
            A = np.zeros((n, n), dtype=float)
            for idx, (u, v) in enumerate(pairs):
                if (mask >> idx) & 1:
                    A[u, v] = A[v, u] = 1.0
            if int(round(float(np.trace(A @ A @ A)))) == 0:
                check_tf_adj(A)
    # 2. Exact equality on disconnected K_{3,4} U K_{2,5}
    A_eq = np.zeros((14, 14), dtype=float)
    A_eq[:3, 3:7] = A_eq[3:7, :3] = A_eq[7:9, 9:14] = A_eq[9:14, 7:9] = 1.0
    lhs, m = check_tf_adj(A_eq)
    assert abs(lhs - m) < 1e-10
    # 3. Non-bipartite triangle-free graphs: C_5, C_7, 10-vertex 3-regular girth-5, 11-vertex chi=4 Mycielskian, and blowups
    C5 = cycle_adj(5)
    for w in [(1, 1, 1, 1, 1), (3, 1, 2, 1, 4), (5, 5, 1, 1, 5)]:
        check_tf_adj(blowup(C5, w))
    check_tf_adj(cycle_adj(7))
    myc = np.zeros((11, 11))
    myc[:5, :5] = myc[:5, 5:10] = myc[5:10, :5] = C5
    myc[5:10, 10] = myc[10, 5:10] = 1.0
    for G in (myc, blowup(myc, [2, 1, 2, 1, 2, 1, 1, 1, 1, 1, 3])):
        check_tf_adj(G)
    g10 = np.zeros((10, 10))
    for i in range(5):
        g10[i, (i + 1) % 5] = g10[(i + 1) % 5, i] = g10[i, 5 + i] = g10[5 + i, i] = 1.0
        g10[5 + i, 5 + (i + 2) % 5] = g10[5 + (i + 2) % 5, 5 + i] = 1.0
    for G in (g10, blowup(g10, [2, 1, 3, 1, 2, 1, 2, 1, 3, 1])):
        check_tf_adj(G)
    # 4. Random maximal triangle-free graphs on n = 12, 15, 18
    rng = random.Random(703)
    for n in (12, 15, 18):
        pairs = [(i, j) for i in range(n) for j in range(i + 1, n)]
        for _ in range(12):
            A = np.zeros((n, n), dtype=float)
            rng.shuffle(pairs)
            for u, v in pairs:
                if float(A[u] @ A[v]) == 0.0:
                    A[u, v] = A[v, u] = 1.0
            check_tf_adj(A)


if __name__ == "__main__":
    run_checks()
    print("PASS: lambda_1^2 + lambda_2^2 <= m held across exhaustive n<=5, odd cycles, 4-chromatic and girth-5 blowups, and random maximal triangle-free graphs")
