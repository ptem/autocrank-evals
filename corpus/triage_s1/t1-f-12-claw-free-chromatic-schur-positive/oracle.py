#!/usr/bin/env python3
"""Oracle for t1-f-12-claw-free-chromatic-schur-positive."""
import itertools
import sys


def line_graph(h_edges):
    n = len(h_edges)
    adj = [0] * n
    for i in range(n):
        for j in range(i + 1, n):
            if set(h_edges[i]) & set(h_edges[j]):
                adj[i] |= (1 << j)
                adj[j] |= (1 << i)
    return n, adj


def is_claw_free(n, adj):
    for c in range(n):
        nbrs = [u for u in range(n) if (adj[c] >> u) & 1]
        for a, b, d in itertools.combinations(nbrs, 3):
            if not ((adj[a] >> b) & 1) and not ((adj[a] >> d) & 1) and not ((adj[b] >> d) & 1):
                return False
    return True


def coeff_s_3333(n, adj):
    # For n = 12, [s_{(3,3,3,3)}] X_G via Jacobi-Trudi / antisymmetrizer on 4 variables:
    # X_G(x1,x2,x3,x4) * prod_{i<j}(x_i - x_j) -> coeff of x1^6 x2^5 x3^4 x4^3.
    # For every permutation pi in S_4 with exponent vector mu = (6,5,4,3) - (3,2,1,0)_pi,
    # sum_{pi in S_4} sgn(pi) * [x^{mu}] X_G.
    # [x^{(a,b,c,d)}] X_G = number of ordered partitions of V into 4 independent sets of sizes (a,b,c,d).
    # Precompute all independent sets of size <= 6.
    indep_by_sz = [[] for _ in range(7)]

    def gen(idx, mask, sz, forbidden):
        indep_by_sz[sz].append(mask)
        if sz == 6:
            return
        for v in range(idx, n):
            if not ((forbidden >> v) & 1):
                gen(v + 1, mask | (1 << v), sz + 1, forbidden | adj[v])

    gen(0, 0, 0, 0)
    indep_sets = [set(L) for L in indep_by_sz]
    full = (1 << n) - 1

    # Cache ordered 4-tuples by sorted shape (since X_G is symmetric!)
    shape_cache = {}

    def count_shape(shape):
        if shape in shape_cache:
            return shape_cache[shape]
        a, b, c, d = shape
        # Count partitions A U B U C U D = full of sizes a, b, c, d (d largest or smallest)
        cnt = 0
        # Pre-index pairs (C, D) by union? Better: iterate A (size a), B disjoint (size b), check C, D
        L_a, L_b, L_c = indep_by_sz[a], indep_by_sz[b], indep_by_sz[c]
        S_d = indep_sets[d]
        for ma in L_a:
            rem1 = full ^ ma
            for mb in L_b:
                if mb & ma:
                    continue
                rem2 = rem1 ^ mb
                for mc in L_c:
                    if (mc & rem2) == mc and (rem2 ^ mc) in S_d:
                        cnt += 1
        shape_cache[shape] = cnt
        return cnt

    # rho = (3, 2, 1, 0); target = (6, 5, 4, 3)
    target = (6, 5, 4, 3)
    rho = (3, 2, 1, 0)
    total = 0
    for perm in itertools.permutations(range(4)):
        inv = sum(1 for i in range(4) for j in range(i + 1, 4) if perm[i] > perm[j])
        sgn = -1 if inv % 2 else 1
        exp = tuple(target[i] - rho[perm[i]] for i in range(4))
        if any(e < 0 or e > 6 for e in exp):
            continue
        shape = tuple(sorted(exp, reverse=True))
        total += sgn * count_shape(shape)
    return total


def check_witness(h_edges):
    n, adj = line_graph(h_edges)
    if n != 12 or not is_claw_free(n, adj):
        return False
    return coeff_s_3333(n, adj) < 0


def discover_counterexample():
    # Search 12-edge graphs built from a 4-cycle with triangles and pendant edges attached
    base = [(0, 1), (1, 2), (2, 3), (3, 0)]
    # Attach two triangles (6 edges) + two pendants (2 edges) at subsets of {0,1,2,3}
    for t1, t2 in itertools.combinations(range(4), 2):
        others = [v for v in range(4) if v not in (t1, t2)]
        h = list(base)
        h += [(t1, 4), (t1, 5), (4, 5), (t2, 6), (t2, 7), (6, 7)]
        h += [(others[0], 8), (others[1], 9)]
        if check_witness(h):
            return h
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        h = discover_counterexample()
        assert check_witness(h)
        # Path line graph P_13 -> L(P_13) = P_12 is Schur-positive
        p13 = [(i, i + 1) for i in range(12)]
        assert not check_witness(p13)
        n, adj = line_graph(h)
        print("OK t1-f-12", coeff_s_3333(n, adj))
