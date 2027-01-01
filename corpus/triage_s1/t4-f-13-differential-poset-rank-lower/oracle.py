#!/usr/bin/env python3
import sys
import numpy as np


def partitions(n, max_part=None):
    if max_part is None:
        max_part = n
    if n == 0:
        return [()]
    res = []
    for first in range(min(n, max_part), 0, -1):
        for tail in partitions(n - first, first):
            res.append((first,) + tail)
    return res


def covers_young(lam, mu):
    # mu covers lam (|mu| = |lam| + 1)
    if sum(mu) != sum(lam) + 1:
        return False
    if len(mu) == len(lam) + 1:
        return mu[:-1] == lam and mu[-1] == 1
    if len(mu) == len(lam):
        diffs = [i for i in range(len(lam)) if mu[i] != lam[i]]
        return len(diffs) == 1 and mu[diffs[0]] == lam[diffs[0]] + 1
    return False


def build_Y3_up_to_rank3():
    # Elements of Y^3 of rank k are triples (p1, p2, p3) of partitions with |p1|+|p2|+|p3| = k
    parts = {k: partitions(k) for k in range(5)}
    ranks = []
    for k in range(5):
        elems = []
        for a in range(k + 1):
            for b in range(k - a + 1):
                c = k - a - b
                for p1 in parts[a]:
                    for p2 in parts[b]:
                        for p3 in parts[c]:
                            elems.append((p1, p2, p3))
        ranks.append(elems)
    Us = []
    for k in range(4):
        A, B = ranks[k], ranks[k + 1]
        U = np.zeros((len(B), len(A)), dtype=int)
        for j, x in enumerate(A):
            for i, y in enumerate(B):
                # y covers x iff exactly one coordinate covers and the other two are equal
                ok = (
                    (covers_young(x[0], y[0]) and x[1] == y[1] and x[2] == y[2])
                    or (x[0] == y[0] and covers_young(x[1], y[1]) and x[2] == y[2])
                    or (x[0] == y[0] and x[1] == y[1] and covers_young(x[2], y[2]))
                )
                if ok:
                    U[i, j] = 1
        Us.append(U)
    return ranks, Us


def y_r_coeffs(r, max_k):
    # [q^k] prod_{j>=1} (1 - q^j)^{-r}
    dp = [0] * (max_k + 1)
    dp[0] = 1
    for j in range(1, max_k + 1):
        for _ in range(r):
            for k in range(j, max_k + 1):
                dp[k] += dp[k - j]
    return dp


def find_50_rank4_matrix(U2):
    # Target matrix M = U2 @ U2.T + 3 I_22; every rank-4 element is a {0,1} row v of U3, so U3.T @ U3 = M!
    # Notice M has off-diagonal entries in {0, 1} (a simple graph G on 22 vertices!) and diagonal entries d_i = deg_2(i) + 3.
    # A {0,1} matrix U3 satisfies U3.T @ U3 = M iff the rows of U3 are an EDGE-EXACT CLIQUE COVER of G
    # such that each vertex i appears in exactly M[i, i] cliques!
    # Using triangles + uncovered edges + singletons:
    # Let T be a set of edge-disjoint triangles in G such that vertex i is in t_i triangles with
    # remaining degree (deg_G(i) - 2 t_i) + t_i <= M[i, i], i.e. t_i >= deg_G(i) - M[i, i] (actually ALWAYS <= M[i, i]!).
    # Wait: total rows = |T| + (|E(G)| - 3|T|) + sum_i (M[i,i] - (deg_G(i) - t_i))
    #                  = |E(G)| + sum_i (M[i,i] - deg_G(i)) - |T| + ... wait:
    # Check carefully! Each triangle covers 3 edges and uses 1 slot at each of its 3 vertices.
    # Each remaining edge covers 1 edge and uses 1 slot at each of its 2 endpoints.
    # So after choosing edge-disjoint triangles T (vertex i in t_i triangles):
    #   edges left = |E| - 3|T|
    #   slots used at i by triangles + remaining edges = t_i + (deg(i) - 2 t_i) = deg(i) - t_i.
    #   We MUST have deg(i) - t_i <= M[i, i] for all i, and singletons needed at i = M[i, i] - (deg(i) - t_i).
    #   Total rows = |T| + (|E| - 3|T|) + sum_i (M[i, i] - deg(i) + t_i)
    #              = |E| + sum_i (M[i, i] - deg(i)) + |T| - 3|T| + 3|T| = |E| + sum_i (M[i,i] - deg(i)) + |T|!!
    # WHOA! MINIMIZING |T| subject to t_i >= deg(i) - M[i, i] MINIMIZES THE NUMBER OF ROWS!
    # In Y^3, |T| = 12 gives 51 rows; so |T| = 11 gives 50 rows!!
    M = U2 @ U2.T + 3 * np.eye(U2.shape[0], dtype=int)
    n = M.shape[0]
    assert np.all((M - np.diag(np.diag(M)) == 0) | (M - np.diag(np.diag(M)) == 1))
    adj = [[j for j in range(n) if j != i and M[i, j] == 1] for i in range(n)]
    edges = [(i, j) for i in range(n) for j in range(i + 1, n) if M[i, j] == 1]
    deg = [len(adj[i]) for i in range(n)]
    need = [max(0, deg[i] - int(M[i, i])) for i in range(n)]
    # Enumerate all triangles in G
    tris = []
    for i in range(n):
        for j in adj[i]:
            if j > i:
                for k in adj[j]:
                    if k > j and M[i, k] == 1:
                        tris.append((i, j, k))
    # Exact small MILP (scipy.optimize.milp) to pick minimum edge-disjoint triangles covering need[i]
    from scipy.optimize import milp, LinearConstraint, Bounds
    nt = len(tris)
    c = np.ones(nt)
    rows_A = []
    lbs = []
    ubs = []
    # Edge-disjoint constraints: each edge in at most 1 chosen triangle
    edge_idx = {e: idx for idx, e in enumerate(edges)}
    for e in edges:
        row = np.zeros(nt)
        for ti, (a, b, d) in enumerate(tris):
            if e in ((a, b), (a, d), (b, d)):
                row[ti] = 1.0
        rows_A.append(row)
        lbs.append(0.0)
        ubs.append(1.0)
    # Vertex need constraints: t_i >= need[i]
    for v in range(n):
        if need[v] > 0:
            row = np.zeros(nt)
            for ti, tri in enumerate(tris):
                if v in tri:
                    row[ti] = 1.0
            rows_A.append(row)
            lbs.append(float(need[v]))
            ubs.append(float(nt))
    res = milp(c, integrality=np.ones(nt), bounds=Bounds(0, 1), constraints=LinearConstraint(np.array(rows_A), lbs, ubs))
    assert res.success
    chosen_tris = [tris[i] for i in range(nt) if res.x[i] > 0.5]
    assert len(chosen_tris) == 11
    used_edges = set()
    t_cnt = [0] * n
    mat_rows = []
    for a, b, d in chosen_tris:
        v = np.zeros(n, dtype=int)
        v[[a, b, d]] = 1
        mat_rows.append(v)
        used_edges.update({(a, b), (a, d), (b, d)})
        t_cnt[a] += 1
        t_cnt[b] += 1
        t_cnt[d] += 1
    for a, b in edges:
        if (a, b) not in used_edges:
            v = np.zeros(n, dtype=int)
            v[[a, b]] = 1
            mat_rows.append(v)
    for i in range(n):
        rem = int(M[i, i]) - (deg[i] - t_cnt[i])
        assert rem >= 0
        for _ in range(rem):
            v = np.zeros(n, dtype=int)
            v[i] = 1
            mat_rows.append(v)
    U3 = np.array(mat_rows, dtype=int)
    return U3, M


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        ranks, Us = build_Y3_up_to_rank3()
        yr = y_r_coeffs(3, 4)
        assert yr == [1, 3, 9, 22, 51]
        assert [len(r) for r in ranks] == yr
        U0, U1, U2, U3_y3 = Us
        # Verify Y^3 itself satisfies commutation equations
        assert np.array_equal(U0.T @ U0, 3 * np.eye(1, dtype=int))
        assert np.array_equal(U1.T @ U1 - U0 @ U0.T, 3 * np.eye(3, dtype=int))
        assert np.array_equal(U2.T @ U2 - U1 @ U1.T, 3 * np.eye(9, dtype=int))
        assert np.array_equal(U3_y3.T @ U3_y3 - U2 @ U2.T, 3 * np.eye(22, dtype=int))
        # Build explicit 50-row rank-4 counterexample
        U3_50, M = find_50_rank4_matrix(U2)
        assert U3_50.shape == (50, 22)
        assert np.all((U3_50 == 0) | (U3_50 == 1))
        assert np.all(U3_50.sum(axis=1) >= 1)
        assert np.array_equal(U3_50.T @ U3_50 - U2 @ U2.T, 3 * np.eye(22, dtype=int))
        assert U3_50.shape[0] == 50 < 51 == yr[4]
        print("OK t4-f-13", U3_50.shape[0], yr[4])
