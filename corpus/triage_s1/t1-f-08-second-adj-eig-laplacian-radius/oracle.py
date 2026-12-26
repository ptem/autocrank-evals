#!/usr/bin/env python3
"""Oracle for t1-f-08-second-adj-eig-laplacian-radius."""
import sys
import numpy as np


def is_connected(n, edges):
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    seen = {0}
    st = [0]
    while st:
        x = st.pop()
        for y in adj[x]:
            if y not in seen:
                seen.add(y)
                st.append(y)
    return len(seen) == n


def spectral_gap(n, edges):
    A = np.zeros((n, n), dtype=float)
    for u, v in edges:
        A[u, v] = A[v, u] = 1.0
    L = np.diag(A.sum(axis=1)) - A
    lam2 = float(np.linalg.eigvalsh(A)[-2])
    mu1 = float(np.linalg.eigvalsh(L)[-1])
    return lam2, mu1


def check_witness(n, edges):
    if n < 2 or not is_connected(n, edges):
        return False
    lam2, mu1 = spectral_gap(n, edges)
    return lam2 > (mu1 - 2.0) + 1e-4


def discover_counterexample():
    rng = np.random.default_rng(17)
    n = 11
    for _ in range(150):
        edges = {(i, i + 1) for i in range(n - 1)}
        for _ in range(int(rng.integers(2, 10))):
            u, v = sorted(rng.choice(n, 2, replace=False))
            edges.add((int(u), int(v)))
        for _ in range(30):
            l2, m1 = spectral_gap(n, edges)
            cur = l2 - (m1 - 2.0)
            if cur > 1e-4:
                return n, sorted(edges)
            best_e, best_v = None, cur
            for u in range(n):
                for v in range(u + 1, n):
                    cand = set(edges)
                    if (u, v) in cand:
                        cand.remove((u, v))
                    else:
                        cand.add((u, v))
                    if not is_connected(n, cand):
                        continue
                    l2n, m1n = spectral_gap(n, cand)
                    val = l2n - (m1n - 2.0)
                    if val > best_v + 1e-9:
                        best_v = val
                        best_e = cand
            if best_e is None:
                break
            edges = best_e
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n, edges = discover_counterexample()
        assert check_witness(n, edges)
        # Complete graph K_6 and cycle C_8 hold
        c8 = [(i, (i + 1) % 8) for i in range(8)]
        assert not check_witness(8, c8)
        print("OK t1-f-08", spectral_gap(n, edges))
