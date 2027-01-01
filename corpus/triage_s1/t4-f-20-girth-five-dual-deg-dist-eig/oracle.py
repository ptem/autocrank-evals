#!/usr/bin/env python3
from collections import deque
import sys
import numpy as np


def build_moore_50():
    # Robertson construction: 5 pentagons P_i (i=0..4, j=0..4) and 5 pentagrams Q_k (k=0..4, l=0..4)
    # Vertex index: P_{i,j} = 5*i + j (0..24), Q_{k,l} = 25 + 5*k + l (25..49)
    edges = []
    for i in range(5):
        for j in range(5):
            edges.append((5 * i + j, 5 * i + (j + 1) % 5))
            edges.append((25 + 5 * i + j, 25 + 5 * i + (j + 2) % 5))
    for i in range(5):
        for j in range(5):
            for k in range(5):
                l = (i * k + j) % 5
                edges.append((5 * i + j, 25 + 5 * k + l))
    return 50, edges


def distance_matrix_and_girth(n, edges):
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    D = np.zeros((n, n), dtype=float)
    girth = 10**9
    for s in range(n):
        dist = [-1] * n
        parent = [-1] * n
        dist[s] = 0
        q = deque([s])
        while q:
            u = q.popleft()
            for w in adj[u]:
                if dist[w] == -1:
                    dist[w] = dist[u] + 1
                    parent[w] = u
                    q.append(w)
                elif parent[u] != w:
                    girth = min(girth, dist[u] + dist[w] + 1)
        D[s, :] = dist
    delta_star = min(sum(len(adj[w]) for w in adj[v]) / len(adj[v]) for v in range(n))
    return D, girth, delta_star


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n, edges = build_moore_50()
        D, girth, dstar = distance_matrix_and_girth(n, edges)
        lmin = float(np.linalg.eigvalsh(D)[0])
        assert girth == 5 and abs(dstar - 7.0) < 1e-12
        assert abs(lmin + 4.0) < 1e-10
        assert dstar > -lmin + 2.9
        # Negative check: Petersen graph hits exact equality 3 == 3
        pet = [(i, (i + 1) % 5) for i in range(5)] + [(5 + i, 5 + (i + 2) % 5) for i in range(5)] + [(i, 5 + i) for i in range(5)]
        Dp, gp, dsp = distance_matrix_and_girth(10, pet)
        assert gp == 5 and abs(dsp - (-float(np.linalg.eigvalsh(Dp)[0]))) < 1e-10
        print("OK t4-f-20", dstar, -lmin)
