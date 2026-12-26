#!/usr/bin/env python3
"""Oracle for t1-f-11-degree-square-edge-product-bound."""
import sys
from fractions import Fraction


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


def zagreb(n, edges):
    deg = [0] * n
    for u, v in edges:
        deg[u] += 1
        deg[v] += 1
    m1 = sum(d * d for d in deg)
    m2 = sum(deg[u] * deg[v] for u, v in edges)
    return m1, m2


def check_witness(n, edges):
    if n < 2 or not edges or not is_connected(n, edges):
        return False
    m1, m2 = zagreb(n, edges)
    return Fraction(m1, n) > Fraction(m2, len(edges))


def discover_counterexample():
    # Parametric search over star K_{1, s} joined by a bridge from a leaf to K_r
    for s in range(3, 20):
        for r in range(3, 8):
            n = 1 + s + r
            edges = [(0, i) for i in range(1, s + 1)]
            base = 1 + s
            for i in range(r):
                for j in range(i + 1, r):
                    edges.append((base + i, base + j))
            edges.append((1, base))
            if check_witness(n, edges):
                return n, edges
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n, edges = discover_counterexample()
        assert check_witness(n, edges)
        # Trees and complete bipartite graphs always hold
        tree = [(0, i) for i in range(1, 10)]
        assert not check_witness(10, tree)
        m1, m2 = zagreb(n, edges)
        print("OK t1-f-11", n, len(edges), float(Fraction(m1, n)), float(Fraction(m2, len(edges))))
