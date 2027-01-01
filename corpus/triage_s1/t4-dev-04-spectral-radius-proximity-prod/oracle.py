#!/usr/bin/env python3
from collections import deque
import sys
import numpy as np


def spectral_proximity_prod(n, edges):
    adj = [[] for _ in range(n)]
    A = np.zeros((n, n), dtype=float)
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
        A[u, v] = A[v, u] = 1.0
    min_avg = float("inf")
    for s in range(n):
        dist = [-1] * n
        dist[s] = 0
        q = deque([s])
        while q:
            u = q.popleft()
            for w in adj[u]:
                if dist[w] == -1:
                    dist[w] = dist[u] + 1
                    q.append(w)
        assert all(d >= 0 for d in dist)
        min_avg = min(min_avg, sum(dist) / (n - 1))
    lam1 = float(np.linalg.eigvalsh(A)[-1])
    return lam1, min_avg, lam1 * min_avg


def lollipop(k, p):
    edges = [(i, j) for i in range(k) for j in range(i + 1, k)]
    prev = 0
    for nxt in range(k, k + p):
        edges.append((prev, nxt))
        prev = nxt
    return k + p, edges


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n, edges = lollipop(6, 5)
        lam1, pi, prod = spectral_proximity_prod(n, edges)
        assert abs(pi - 2.0) < 1e-12 and prod > (n - 1) + 0.05
        # Negative test: all lollipops with n <= 10 satisfy the bound
        for k in range(3, 10):
            for p in range(0, 11 - k):
                nn, ee = lollipop(k, p)
                if nn >= 3:
                    _, _, pr = spectral_proximity_prod(nn, ee)
                    assert pr <= (nn - 1) + 1e-9
        print("OK t4-dev-04", lam1, pi, prod)
