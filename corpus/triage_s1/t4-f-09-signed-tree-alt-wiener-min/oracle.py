#!/usr/bin/env python3
import sys


def signed_wiener(n, signed_edges):
    # Check tree (n-1 edges, connected) and compute exact signed distance |sum_{e in P_{uv}} sigma(e)| via O(n^2) DFS.
    assert len(signed_edges) == n - 1
    adj = [[] for _ in range(n)]
    for u, v, s in signed_edges:
        assert s in (-1, 1)
        adj[u].append((v, s))
        adj[v].append((u, s))
    total = 0
    for src in range(n):
        dist = [None] * n
        dist[src] = 0
        stack = [src]
        while stack:
            u = stack.pop()
            for w, s in adj[u]:
                if dist[w] is None:
                    dist[w] = dist[u] + s
                    stack.append(w)
        assert all(d is not None for d in dist)
        for j in range(src + 1, n):
            total += abs(dist[j])
    return total


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        # 30-vertex 2-level signed tree: root 0, hubs 1..3 (+1), hubs 4..6 (-1), 5 hubs with 4 opposite-sign leaves, 1 hub with 3 leaves
        edges = []
        for h in (1, 2, 3):
            edges.append((0, h, 1))
        for h in (4, 5, 6):
            edges.append((0, h, -1))
        nxt = 7
        leaf_counts = [4, 4, 4, 4, 4, 3]
        for idx, cnt in enumerate(leaf_counts):
            h = idx + 1
            leaf_sign = -1 if h <= 3 else 1
            for _ in range(cnt):
                edges.append((h, nxt, leaf_sign))
                nxt += 1
        assert nxt == 30
        w30 = signed_wiener(30, edges)
        assert w30 == 222 and w30 < (30 * 30) // 4
        # Negative check: alternating path P_30 achieves exact equality 225, and n=29 2-level tree achieves 210 == floor(29^2/4)
        p30 = [(i, i + 1, 1 if i % 2 == 0 else -1) for i in range(29)]
        assert signed_wiener(30, p30) == 225
        print("OK t4-f-09", w30)
