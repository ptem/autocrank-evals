#!/usr/bin/env python3
"""Oracle for t1-f-17-tree-laplacian-permanent-ratio."""
from fractions import Fraction
import sys


def is_tree(n, edges):
    if len(edges) != n - 1:
        return False
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    seen = {0}
    st = [0]
    while st:
        x = st.pop()
        for y in adj[x]:
            if y not in seen:
                seen.add(y)
                st.append(y)
    return len(seen) == n


def tree_pi(n, edges):
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    deg = [len(adj[i]) for i in range(n)]

    def dp(u, p):
        children = [v for v in adj[u] if v != p]
        ch_vals = [dp(v, u) for v in children]
        free = Fraction(1)
        for f_v, m_v in ch_vals:
            free *= (f_v + m_v)
        matched = Fraction(0)
        for idx, v in enumerate(children):
            f_v, m_v = ch_vals[idx]
            rest = Fraction(1)
            for j, (fj, mj) in enumerate(ch_vals):
                if j != idx:
                    rest *= (fj + mj)
            matched += Fraction(1, deg[u] * deg[v]) * f_v * rest
        return free, matched

    f0, m0 = dp(0, -1)
    return f0 + m0


def check_witness(n, edges):
    if n < 3 or n % 2 != 1 or not is_tree(n, edges):
        return False
    rhs = Fraction(2) * (Fraction(3, 2) ** ((n - 3) // 2))
    return tree_pi(n, edges) > rhs


def discover_counterexample():
    # Search 3-hub trees (path h0-h1-h2 with a, b, c pendant 2-edge legs)
    for a in range(1, 6):
        for b in range(1, 6):
            for c in range(1, 6):
                edges = [(0, 1), (1, 2)]
                nxt = 3
                for hub, cnt in ((0, a), (1, b), (2, c)):
                    for _ in range(cnt):
                        edges.append((hub, nxt))
                        edges.append((nxt, nxt + 1))
                        nxt += 2
                if check_witness(nxt, edges):
                    return nxt, edges
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n, edges = discover_counterexample()
        assert check_witness(n, edges)
        # Subdivided star on 15 vertices achieves exact equality (not >)
        sub = []
        for i in range(7):
            sub.append((0, 1 + 2 * i))
            sub.append((1 + 2 * i, 2 + 2 * i))
        assert not check_witness(15, sub)
        print("OK t1-f-17", n, float(tree_pi(n, edges)))
