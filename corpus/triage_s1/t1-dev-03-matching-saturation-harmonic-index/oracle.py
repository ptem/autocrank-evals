#!/usr/bin/env python3
"""Oracle for t1-dev-03-matching-saturation-harmonic-index."""
import sys
from fractions import Fraction
import numpy as np


def is_connected(n, edges):
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    seen = {0}
    stack = [0]
    while stack:
        x = stack.pop()
        for y in adj[x]:
            if y not in seen:
                seen.add(y)
                stack.append(y)
    return len(seen) == n


def harmonic_index(n, edges):
    deg = [0] * n
    for u, v in edges:
        deg[u] += 1
        deg[v] += 1
    return sum(Fraction(2, deg[u] + deg[v]) for u, v in edges)


def min_maximal_matching(n, edges):
    # Exact branch-and-bound over edges
    best = [n]
    edge_list = list(edges)

    def dfs(used_mask, k):
        if k >= best[0]:
            return
        # Find first uncovered edge
        avail = [(u, v) for u, v in edge_list if not ((used_mask >> u) & 1) and not ((used_mask >> v) & 1)]
        if not avail:
            best[0] = k
            return
        u0, v0 = avail[0]
        # Any maximal matching must cover u0 or v0 (either take (u0,v0) or another incident edge)
        candidates = [(u, v) for u, v in avail if u in (u0, v0) or v in (u0, v0)]
        for u, v in candidates:
            dfs(used_mask | (1 << u) | (1 << v), k + 1)

    dfs(0, 0)
    return best[0]


def check_witness(n, edges):
    if n < 2 or not is_connected(n, edges):
        return False
    return Fraction(min_maximal_matching(n, edges)) > harmonic_index(n, edges)


def discover_counterexample():
    rng = np.random.default_rng(1)
    n = 9
    # Generic connected graph simulated annealing on n = 9
    for _ in range(200):
        edges = set()
        for i in range(1, n):
            edges.add((int(rng.integers(0, i)), i))
        for _ in range(int(rng.integers(2, 10))):
            u, v = sorted(rng.choice(n, 2, replace=False))
            edges.add((int(u), int(v)))
        cur = float(Fraction(min_maximal_matching(n, edges)) - harmonic_index(n, edges))
        for step in range(120):
            if cur > 1e-6:
                return n, sorted(edges)
            u, v = sorted(rng.choice(n, 2, replace=False))
            e = (int(u), int(v))
            cand = set(edges)
            if e in cand:
                cand.remove(e)
            else:
                cand.add(e)
            if not is_connected(n, cand):
                continue
            nv = float(Fraction(min_maximal_matching(n, cand)) - harmonic_index(n, cand))
            temp = 0.25 * (1.0 - step / 120.0) + 0.01
            if nv >= cur or rng.random() < np.exp((nv - cur) / temp):
                edges, cur = cand, nv
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n, edges = discover_counterexample()
        assert check_witness(n, edges)
        # Complete graph K_5 holds
        k5 = [(i, j) for i in range(5) for j in range(i + 1, 5)]
        assert not check_witness(5, k5)
        print("OK t1-dev-03", min_maximal_matching(n, edges), float(harmonic_index(n, edges)))
