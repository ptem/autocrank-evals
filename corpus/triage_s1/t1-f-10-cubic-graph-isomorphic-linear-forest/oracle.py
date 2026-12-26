#!/usr/bin/env python3
"""Oracle for t1-f-10-cubic-graph-isomorphic-linear-forest."""
import sys


def linear_forest_signature(n, edges):
    # Returns sorted tuple of path vertex-counts if (n, edges) is a linear forest, else None
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    if any(len(a) > 2 for a in adj):
        return None
    seen = [False] * n
    lens = []
    for i in range(n):
        if seen[i]:
            continue
        # BFS component; must have no cycle (edges == verts - 1)
        comp = [i]
        seen[i] = True
        ec = 0
        q = [i]
        while q:
            x = q.pop()
            ec += len(adj[x])
            for y in adj[x]:
                if not seen[y]:
                    seen[y] = True
                    comp.append(y)
                    q.append(y)
        if ec // 2 != len(comp) - 1:
            return None
        lens.append(len(comp))
    lens.sort()
    return tuple(lens)


def component_signature_pairs(n, edges):
    # Enumerate all (sig1, sig2) pairs for edge bipartitions into two linear forests
    m = len(edges)
    deg1 = [0] * n
    deg2 = [0] * n
    e1 = []
    e2 = []
    pairs = set()

    def dfs(idx):
        if idx == m:
            s1 = linear_forest_signature(n, e1)
            if s1 is None:
                return
            s2 = linear_forest_signature(n, e2)
            if s2 is not None:
                pairs.add((s1, s2))
            return
        u, v = edges[idx]
        if deg1[u] < 2 and deg1[v] < 2:
            deg1[u] += 1
            deg1[v] += 1
            e1.append((u, v))
            dfs(idx + 1)
            e1.pop()
            deg1[u] -= 1
            deg1[v] -= 1
        if deg2[u] < 2 and deg2[v] < 2:
            deg2[u] += 1
            deg2[v] += 1
            e2.append((u, v))
            dfs(idx + 1)
            e2.pop()
            deg2[u] -= 1
            deg2[v] -= 1

    dfs(0)
    return pairs


def has_isomorphic_partition(components):
    # components: list of (n_c, edges_c)
    # Build set of combined (s1, s2) multiset pairs
    cur = {((), ())}
    for nc, ec in components:
        cp = component_signature_pairs(nc, ec)
        nxt = set()
        for a1, a2 in cur:
            for b1, b2 in cp:
                nxt.add((tuple(sorted(a1 + b1)), tuple(sorted(a2 + b2))))
        cur = nxt
    return any(s1 == s2 for s1, s2 in cur)


def check_witness(components):
    n_tot = sum(nc for nc, _ in components)
    if n_tot == 0 or n_tot % 4 != 0:
        return False
    for nc, ec in components:
        deg = [0] * nc
        for u, v in ec:
            deg[u] += 1
            deg[v] += 1
        if any(d != 3 for d in deg):
            return False
    return not has_isomorphic_partition(components)


def discover_counterexample():
    # Small catalog of standard connected cubic building blocks on 4, 6, 8, 10 vertices
    k4 = (4, [(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)])
    k33 = (6, [(i, 3 + j) for i in range(3) for j in range(3)])
    prism = (6, [(0,1),(1,2),(2,0),(3,4),(4,5),(5,3),(0,3),(1,4),(2,5)])
    # Bridged two once-subdivided K_4 (10 vertices)
    b10 = (10, [(0,2),(0,3),(1,2),(1,3),(2,3),(0,4),(1,4),(5,7),(5,8),(6,7),(6,8),(7,8),(5,9),(6,9),(4,9)])
    blocks = [k4, k33, prism, b10]
    for a in blocks:
        for b in blocks:
            if (a[0] + b[0]) % 4 == 0 and check_witness([a, b]):
                return [a, b]
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        comps = discover_counterexample()
        assert check_witness(comps)
        # K_4 and K_{3,3} U K_{3,3} DO admit isomorphic linear-forest partitions
        k4 = (4, [(0,1),(0,2),(0,3),(1,2),(1,3),(2,3)])
        assert not check_witness([k4])
        print("OK t1-f-10", [c[0] for c in comps])
