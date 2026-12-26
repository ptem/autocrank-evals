#!/usr/bin/env python3
"""Oracle for t1-f-09-bondage-number-three-halves-degree."""
import itertools
import sys
import numpy as np


def min_dom_sets_cubic(n, edges):
    # For 3-regular graph on n=18, gamma >= ceil(18/4) = 5.
    closed = [1 << i for i in range(n)]
    for u, v in edges:
        closed[u] |= (1 << v)
        closed[v] |= (1 << u)
    full = (1 << n) - 1
    # Check size 5 first
    for comb in itertools.combinations(range(n), 5):
        m = 0
        for v in comb:
            m |= closed[v]
        if m == full:
            return 5, [comb]
    # Collect all size-6 dominating sets via fast branch
    # Since closed neighborhood size is 4, pick uncovered vertex v with fewest coverers
    sets = []

    def dfs(start, chosen, covered, rem):
        if covered == full:
            if rem == 0:
                sets.append(tuple(chosen))
            return
        if rem == 0:
            return
        # Lower bound: each remaining vertex covers at most 4 uncovered vertices
        unc = (full ^ covered).bit_count()
        if unc > 4 * rem:
            return
        # Pick lowest uncovered vertex u
        u = (full ^ covered & -(full ^ covered)).bit_length() - 1
        # Must pick some w in N[u] with w >= start
        cands = closed[u]
        while cands:
            lsb = cands & -cands
            w = lsb.bit_length() - 1
            cands ^= lsb
            if w >= start:
                chosen.append(w)
                dfs(w + 1, chosen, covered | closed[w], rem - 1)
                chosen.pop()

    # Use canonical ordered search without missing subsets: pick any coverer of u, deduplicate
    seen = set()

    def dfs2(chosen_mask, covered, rem):
        if covered == full:
            if rem == 0:
                seen.add(chosen_mask)
            return
        unc_mask = full ^ covered
        if rem == 0 or unc_mask.bit_count() > 4 * rem:
            return
        u = (unc_mask & -unc_mask).bit_length() - 1
        cands = closed[u] & ~chosen_mask
        while cands:
            lsb = cands & -cands
            w = lsb.bit_length() - 1
            cands ^= lsb
            dfs2(chosen_mask | lsb, covered | closed[w], rem - 1)

    dfs2(0, 0, 6)
    return 6, [tuple(i for i in range(n) if (m >> i) & 1) for m in seen]


def has_hitting_set_le_4(n, edges, mds_list):
    # Each MDS D is broken by deleting an edge e iff there is some v not in D whose ONLY neighbor in D is the other endpoint of e.
    # For each D, compute mask of edges whose deletion breaks D (an edge breaks D iff its removal leaves some vertex undominated; wait:
    # removing a SET F of edges breaks D iff there is some v not in D such that ALL edges from v to D are in F!).
    # So for each D, build the list of subsets {edges from v to D} for each v not in D: F breaks D iff F contains at least one such subset.
    # Faster exact check: check if ANY 4-subset F of edges breaks ALL D in mds_list.
    edge_idx = {tuple(sorted(e)): i for i, e in enumerate(edges)}
    adj = [[] for _ in range(n)]
    for u, v in edges:
        idx = edge_idx[(min(u, v), max(u, v))]
        adj[u].append((v, idx))
        adj[v].append((u, idx))
    # For each D, record minimal edge-sets S (bitmasks) that break D (size <= 3 since deg=3)
    breakers = []
    for D in mds_list:
        Dset = set(D)
        req = set()
        for v in range(n):
            if v in Dset:
                continue
            mask = 0
            for nb, eidx in adj[v]:
                if nb in Dset:
                    mask |= (1 << eidx)
            req.add(mask)
        breakers.append(list(req))
    # Recursive hitting search for F of size <= 4 (pick D with fewest breaking options)
    def can_break(rem_idx, cur_mask, used):
        if not rem_idx:
            return True
        if used == 4:
            return False
        # Pick D with smallest number of options compatible with <= 4 - used additional edges
        best_pos = -1
        best_opts = None
        for pos, bi in enumerate(rem_idx):
            opts = [m for m in breakers[bi] if (m | cur_mask).bit_count() <= 4]
            if not opts:
                return False
            if best_opts is None or len(opts) < len(best_opts):
                best_opts = opts
                best_pos = pos
                if len(opts) == 1:
                    break
        for m in best_opts:
            nm = cur_mask | m
            nxt = [bi for bi in rem_idx if not any((bm & nm) == bm for bm in breakers[bi])]
            if can_break(nxt, nm, nm.bit_count()):
                return True
        return False

    return can_break(list(range(len(breakers))), 0, 0)


def check_witness(n, edges):
    deg = [0] * n
    for u, v in edges:
        deg[u] += 1
        deg[v] += 1
    Delta = max(deg)
    if Delta != 3 or n != 18:
        return False
    gamma, mds = min_dom_sets_cubic(n, edges)
    if gamma != 6 or not mds:
        return False
    return not has_hitting_set_le_4(n, edges, mds)


def discover_counterexample():
    rng = np.random.default_rng(42)
    # Random 3-regular bipartite graphs on 9 + 9 = 18 vertices via 3 disjoint matchings
    for _ in range(2500):
        p1 = rng.permutation(9)
        while True:
            p2 = rng.permutation(9)
            if all(p2[i] != p1[i] for i in range(9)):
                break
        for _ in range(30):
            p3 = rng.permutation(9)
            if all(p3[i] != p1[i] and p3[i] != p2[i] for i in range(9)):
                break
        else:
            continue
        elist = sorted(
            {(i, 9 + int(p1[i])) for i in range(9)}
            | {(i, 9 + int(p2[i])) for i in range(9)}
            | {(i, 9 + int(p3[i])) for i in range(9)}
        )
        if check_witness(18, elist):
            return 18, elist
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n, edges = discover_counterexample()
        assert check_witness(n, edges)
        # 3-regular K_{3,3} on 6 vertices has b <= 4 <= 4.5 (not n=18; test a 3-regular n=18 with gamma=5: 3 disjoint K_{3,3} has gamma=6, b=3)
        disj = []
        for b in range(3):
            for i in range(3):
                for j in range(3):
                    disj.append((6 * b + i, 6 * b + 3 + j))
        assert not check_witness(18, disj)
        print("OK t1-f-09", n, len(edges))
