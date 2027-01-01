"""Sanity check: verify alpha(G) = a(G) and a(G) >= n/2 <=> alpha'(G) = a(G) on bipartite graphs."""
import numpy as np


def invariants(n, edges):
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    degs = sorted(len(adj[v]) for v in range(n))
    m = len(edges)
    a = 0
    s = 0
    for k, d in enumerate(degs, 1):
        if s + d <= m:
            s += d
            a = k
        else:
            break
    alpha = 0
    best_diff = 0
    alpha_crit = 0
    for mask in range(1 << n):
        verts = [v for v in range(n) if (mask >> v) & 1]
        if any(verts[j] in adj[verts[i]] for i in range(len(verts)) for j in range(i + 1, len(verts))):
            continue
        alpha = max(alpha, len(verts))
        nbrs = set()
        for v in verts:
            nbrs |= adj[v]
        diff = len(verts) - len(nbrs)
        if diff > best_diff:
            best_diff = diff
            alpha_crit = len(verts)
        elif diff == best_diff:
            alpha_crit = max(alpha_crit, len(verts))
    return a, alpha, alpha_crit


def main():
    rng = np.random.default_rng(2025)
    tested = 0
    matched = 0
    # Trees, paths, even cycles, and random bipartite graphs
    fixed = [
        (4, [(0, 1), (1, 2), (2, 3), (3, 0)]),
        (6, [(0, 1), (1, 2), (2, 3), (3, 4), (4, 5), (5, 0)]),
        (5, [(0, 1), (0, 2), (0, 3), (0, 4)]),
        (6, [(0, 1), (1, 2), (1, 3), (3, 4), (4, 5)]),
    ]
    for n, edges in fixed:
        a, al, alc = invariants(n, edges)
        if a >= n / 2:
            assert (al == a) == (alc == a), f"Fixed bipartite mismatch: {(a, al, alc)}"
            tested += 1
            if al == a:
                matched += 1
    for _ in range(120):
        n1 = int(rng.integers(2, 6))
        n2 = int(rng.integers(2, 6))
        n = n1 + n2
        edges = [(i, n1 + j) for i in range(n1) for j in range(n2) if rng.random() < 0.45]
        a, al, alc = invariants(n, edges)
        if a >= n / 2:
            assert (al == a) == (alc == a), f"Random bipartite mismatch: {(n, a, al, alc)}"
            tested += 1
            if al == a:
                matched += 1
    print(f"OK: verified equivalence across {tested} bipartite graphs ({matched} with alpha = a = alpha').")


if __name__ == "__main__":
    main()
