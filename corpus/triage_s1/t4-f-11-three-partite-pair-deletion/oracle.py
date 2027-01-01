#!/usr/bin/env python3
import sys


def gp_edges(m, k):
    # Vertices 0..m-1 outer cycle, m..2m-1 inner star
    edges = []
    for i in range(m):
        edges.append((i, (i + 1) % m))
        edges.append((i, m + i))
        edges.append((m + i, m + (i + k) % m))
    return 2 * m, edges


def find_proper_3_edge_coloring(n_v, edges):
    # Backtracking with MRV on a small cubic graph (33 edges)
    n_e = len(edges)
    inc = [[] for _ in range(n_v)]
    for ei, (u, v) in enumerate(edges):
        inc[u].append(ei)
        inc[v].append(ei)
    adj_e = [set() for _ in range(n_e)]
    for v_edges in inc:
        for a in v_edges:
            for b in v_edges:
                if a != b:
                    adj_e[a].add(b)
    colors = [-1] * n_e
    # Fix colors of edges at vertex 0 to break symmetry
    for c, ei in enumerate(inc[0]):
        colors[ei] = c

    def solve(remaining):
        if remaining == 0:
            return True
        best_e = -1
        best_opts = None
        for ei in range(n_e):
            if colors[ei] == -1:
                used = {colors[nb] for nb in adj_e[ei] if colors[nb] != -1}
                opts = [c for c in (0, 1, 2) if c not in used]
                if not opts:
                    return False
                if best_opts is None or len(opts) < len(best_opts):
                    best_e = ei
                    best_opts = opts
                    if len(opts) == 1:
                        break
        for c in best_opts:
            colors[best_e] = c
            if solve(remaining - 1):
                return True
            colors[best_e] = -1
        return False

    ok = solve(n_e - len(inc[0]))
    assert ok
    return colors


def max_indep_sets(n_v, edges):
    # Matchings of line hypergraph L(G) == independent vertex sets of G!
    adj = [0] * n_v
    for u, v in edges:
        adj[u] |= 1 << v
        adj[v] |= 1 << u
    best_size = [0]
    best_sets = []

    def dfs(cand, chosen, size):
        if size + cand.bit_count() < best_size[0]:
            return
        if cand == 0:
            if size > best_size[0]:
                best_size[0] = size
                best_sets.clear()
                best_sets.append(chosen)
            elif size == best_size[0]:
                best_sets.append(chosen)
            return
        lsb = cand & -cand
        v = lsb.bit_length() - 1
        rest = cand ^ lsb
        dfs(rest & ~adj[v], chosen | lsb, size + 1)
        dfs(rest, chosen, size)

    dfs((1 << n_v) - 1, 0, 0)
    return best_size[0], best_sets


def has_pair_hitting_all(n_v, edges):
    nu, max_m = max_indep_sets(n_v, edges)
    # Vertex e_idx of H = edge (u, v) of G; a matching M of H (indep set S of G) contains e_idx iff u in S or v in S!
    n_e = len(edges)
    cover_masks = []
    for u, v in edges:
        m = 0
        for idx, S in enumerate(max_m):
            if ((S >> u) & 1) or ((S >> v) & 1):
                m |= 1 << idx
        cover_masks.append(m)
    all_bits = (1 << len(max_m)) - 1
    for i in range(n_e):
        for j in range(i + 1, n_e):
            if (cover_masks[i] | cover_masks[j]) == all_bits:
                return True, nu, len(max_m)
    return False, nu, len(max_m)


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n_v, edges = gp_edges(11, 2)
        colors = find_proper_3_edge_coloring(n_v, edges)
        # Verify 3-partite 3-uniformity of line hypergraph
        inc = [[] for _ in range(n_v)]
        for ei, (u, v) in enumerate(edges):
            inc[u].append(ei)
            inc[v].append(ei)
        for v in range(n_v):
            assert len(inc[v]) == 3 and len({colors[ei] for ei in inc[v]}) == 3
        hit, nu, cnt = has_pair_hitting_all(n_v, edges)
        assert nu == 8 and cnt == 319 and not hit
        # Negative check: GP(7, 2) DOES admit a 2-vertex hitting pair
        nv7, e7 = gp_edges(7, 2)
        find_proper_3_edge_coloring(nv7, e7)
        hit7, _, _ = has_pair_hitting_all(nv7, e7)
        assert hit7
        print("OK t4-f-11", nu, cnt)
