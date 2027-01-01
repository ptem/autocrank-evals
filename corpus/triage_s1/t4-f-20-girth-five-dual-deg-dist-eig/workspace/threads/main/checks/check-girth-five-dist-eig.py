#!/usr/bin/env python3
"""Falsification search for delta*(G) <= -lambda_min(D(G)) on connected graphs of girth >= 5."""
from collections import deque
import random
import numpy as np


def check_graph(n, edges):
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    D = np.zeros((n, n), dtype=float)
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
        D[s, :] = dist
    # Check girth >= 5 (no C3 or C4)
    for u in range(n):
        nbrs = set(adj[u])
        for v in nbrs:
            assert len(nbrs & set(adj[v])) == 0
        for w in range(u + 1, n):
            if w not in nbrs:
                assert len(nbrs & set(adj[w])) <= 1
    delta_star = min(sum(len(adj[w]) for w in adj[v]) / len(adj[v]) for v in range(n))
    lmin = float(np.linalg.eigvalsh(D)[0])
    assert delta_star <= -lmin + 1e-9


def run_checks():
    # Cycles C_5..C_20
    for n in range(5, 21):
        check_graph(n, [(i, (i + 1) % n) for i in range(n)])
    # 3-regular girth-5 prism-star graphs on 2m vertices for m = 5, 7, 9
    for m in (5, 7, 9):
        edges = [(i, (i + 1) % m) for i in range(m)] + [(i, m + i) for i in range(m)] + [(m + i, m + (i + 2) % m) for i in range(m)]
        check_graph(2 * m, edges)
    # Random greedy girth >= 5 graphs up to n = 20
    rng = random.Random(55)
    for n in (12, 16, 20):
        for _ in range(12):
            edges = [(i, i + 1) for i in range(n - 1)]
            adj = [set() for _ in range(n)]
            for u, v in edges:
                adj[u].add(v)
                adj[v].add(u)
            pairs = [(u, v) for u in range(n) for v in range(u + 2, n)]
            rng.shuffle(pairs)
            for u, v in pairs:
                # Adding (u, v) keeps girth >= 5 iff dist(u, v) >= 4
                dist = [-1] * n
                dist[u] = 0
                q = deque([u])
                while q:
                    x = q.popleft()
                    for y in adj[x]:
                        if dist[y] == -1:
                            dist[y] = dist[x] + 1
                            q.append(y)
                if dist[v] >= 4:
                    edges.append((u, v))
                    adj[u].add(v)
                    adj[v].add(u)
            check_graph(n, edges)


if __name__ == "__main__":
    run_checks()
    print("PASS: delta*(G) <= -lambda_min(D(G)) held on cycles, 3-regular girth-5 graphs, and random girth>=5 graphs n<=20")
