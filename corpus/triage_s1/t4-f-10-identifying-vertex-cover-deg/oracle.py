#!/usr/bin/env python3
import sys


def exact_tau_d(n, edges):
    # Brute force exact check over all subsets (fast for n <= 12)
    edge_sets = [frozenset((u, v)) for u, v in edges]
    best = n
    for mask in range(1 << n):
        k = mask.bit_count()
        if k >= best:
            continue
        seen = set()
        ok = True
        for u, v in edges:
            key = frozenset(x for x in (u, v) if (mask >> x) & 1)
            if not key or key in seen:
                ok = False
                break
            seen.add(key)
        if ok:
            best = k
    return best


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n = 8
        edges = [(0, 1), (0, 2), (0, 3), (0, 4), (1, 2), (1, 5), (2, 6), (3, 7), (4, 7), (5, 7), (6, 7)]
        deg = [0] * n
        for u, v in edges:
            deg[u] += 1
            deg[v] += 1
        Delta = max(deg)
        m = len(edges)
        assert Delta == 4 and m == 11
        tau = exact_tau_d(n, edges)
        assert tau == 7
        assert (Delta * Delta + 1) * tau > Delta * (Delta - 1) * n + 2 * m  # 119 > 118
        # Negative check: Petersen graph (n=10, m=15, Delta=3) hits exact equality 9 == 90/10
        pet_edges = (
            [(i, (i + 1) % 5) for i in range(5)]
            + [(5 + i, 5 + (i + 2) % 5) for i in range(5)]
            + [(i, 5 + i) for i in range(5)]
        )
        assert exact_tau_d(10, pet_edges) == 9
        print("OK t4-f-10", tau, (Delta * (Delta - 1) * n + 2 * m) / (Delta * Delta + 1))
