"""Exact rational verification suite for real symmetric congruence eigenvalue-sign invariance."""

from fractions import Fraction
import math


def exact_gcd(a, b):
    """Compute greatest common divisor via repeated remainder reduction."""
    a, b = abs(a), abs(b)
    while b:
        a, b = b, a % b
    return a


def exact_lcm(a, b):
    """Compute least common multiple of nonzero integers."""
    if a == 0 or b == 0:
        return 0
    return abs(a // exact_gcd(a, b) * b)


def fraction_matrix_zero(rows, cols):
    """Construct an exact rational zero matrix of shape (rows, cols)."""
    return [[Fraction(0) for _ in range(cols)] for _ in range(rows)]


def fraction_matrix_identity(n):
    """Construct the n x n exact rational identity matrix."""
    return [[Fraction(1 if i == j else 0) for j in range(n)] for i in range(n)]


def fraction_matrix_transpose(A):
    """Return the exact rational transpose of matrix A."""
    if not A:
        return []
    r, c = len(A), len(A[0])
    return [[A[i][j] for i in range(r)] for j in range(c)]


def fraction_matrix_add(A, B):
    """Compute exact rational matrix sum A + B."""
    r, c = len(A), len(A[0])
    return [[A[i][j] + B[i][j] for j in range(c)] for i in range(r)]


def fraction_matrix_sub(A, B):
    """Compute exact rational matrix difference A - B."""
    r, c = len(A), len(A[0])
    return [[A[i][j] - B[i][j] for j in range(c)] for i in range(r)]


def fraction_matrix_mul(A, B):
    """Compute exact rational matrix product A @ B."""
    r, k, c = len(A), len(A[0]), len(B[0])
    out = fraction_matrix_zero(r, c)
    for i in range(r):
        for t in range(k):
            v = A[i][t]
            if v != 0:
                for j in range(c):
                    out[i][j] += v * B[t][j]
    return out


def fraction_matrix_trace(A):
    """Compute exact rational trace of square matrix A."""
    return sum((A[i][i] for i in range(len(A))), Fraction(0))


def fraction_matrix_det(A):
    """Compute exact rational determinant via row elimination with partial pivoting."""
    n = len(A)
    if n == 0:
        return Fraction(1)
    M = [[Fraction(x) for x in row] for row in A]
    sign = 1
    det = Fraction(1)
    for col in range(n):
        piv = None
        for r in range(col, n):
            if M[r][col] != 0:
                piv = r
                break
        if piv is None:
            return Fraction(0)
        if piv != col:
            M[col], M[piv] = M[piv], M[col]
            sign = -sign
        pv = M[col][col]
        det *= pv
        for r in range(col + 1, n):
            fac = M[r][col] / pv
            if fac != 0:
                for j in range(col, n):
                    M[r][j] -= fac * M[col][j]
    return det * sign


def fraction_matrix_rank(A):
    """Compute exact rational matrix rank via row echelon reduction."""
    if not A or not A[0]:
        return 0
    M = [[Fraction(x) for x in row] for row in A]
    rows, cols = len(M), len(M[0])
    rank = 0
    for col in range(cols):
        piv = None
        for r in range(rank, rows):
            if M[r][col] != 0:
                piv = r
                break
        if piv is None:
            continue
        M[rank], M[piv] = M[piv], M[rank]
        pv = M[rank][col]
        for j in range(col, cols):
            M[rank][j] /= pv
        for r in range(rows):
            if r != rank and M[r][col] != 0:
                fac = M[r][col]
                for j in range(col, cols):
                    M[r][j] -= fac * M[rank][j]
        rank += 1
    return rank


def fraction_matrix_inverse(A):
    """Compute exact rational inverse of a nonsingular square matrix via full row reduction."""
    n = len(A)
    aug = [
        [Fraction(A[i][j]) for j in range(n)] + [Fraction(1 if i == j else 0) for j in range(n)]
        for i in range(n)
    ]
    for col in range(n):
        piv = None
        for r in range(col, n):
            if aug[r][col] != 0:
                piv = r
                break
        if piv is None:
            raise ValueError("singular matrix")
        aug[col], aug[piv] = aug[piv], aug[col]
        pv = aug[col][col]
        for j in range(2 * n):
            aug[col][j] /= pv
        for r in range(n):
            if r != col and aug[r][col] != 0:
                fac = aug[r][col]
                for j in range(2 * n):
                    aug[r][j] -= fac * aug[col][j]
    return [row[n:] for row in aug]


def fraction_charpoly_trace(A):
    """Compute exact characteristic polynomial det(x I - A) as ascending list [c_0, ..., c_n] via trace recurrence."""
    n = len(A)
    if n == 0:
        return [Fraction(1)]
    I = fraction_matrix_identity(n)
    B = fraction_matrix_identity(n)
    coeffs_desc = [Fraction(1)]
    for k in range(1, n + 1):
        M = fraction_matrix_mul(A, B)
        ck = -fraction_matrix_trace(M) / Fraction(k)
        coeffs_desc.append(ck)
        B = fraction_matrix_add(M, [[ck * I[i][j] for j in range(n)] for i in range(n)])
    return list(reversed(coeffs_desc))


def poly_trim_q(p):
    """Trim trailing zero coefficients of an ascending Fraction polynomial."""
    p = list(p)
    while len(p) > 1 and p[-1] == 0:
        p.pop()
    return p


def poly_deriv_q(p):
    """Compute formal derivative of ascending Fraction polynomial p."""
    if len(p) <= 1:
        return [Fraction(0)]
    return poly_trim_q([p[i] * Fraction(i) for i in range(1, len(p))])


def poly_divmod_q(a, b):
    """Compute exact quotient and remainder of Fraction polynomials a / b."""
    a = poly_trim_q(a)
    b = poly_trim_q(b)
    db = len(b) - 1
    if db == 0 and b[0] == 0:
        raise ZeroDivisionError("zero polynomial divisor")
    if len(a) - 1 < db:
        return [Fraction(0)], a
    q = [Fraction(0)] * (len(a) - db)
    rem = list(a)
    lead = b[-1]
    for shift in range(len(a) - 1 - db, -1, -1):
        coef = rem[shift + db] / lead
        q[shift] = coef
        if coef != 0:
            for j in range(db + 1):
                rem[shift + j] -= coef * b[j]
    return poly_trim_q(q), poly_trim_q(rem)


def poly_gcd_q(a, b):
    """Compute monic GCD of two ascending Fraction polynomials."""
    a, b = poly_trim_q(a), poly_trim_q(b)
    while not (len(b) == 1 and b[0] == 0):
        _, r = poly_divmod_q(a, b)
        a, b = b, r
    if a[-1] != 0:
        lead = a[-1]
        a = [c / lead for c in a]
    return a


def poly_squarefree_part_q(p):
    """Return square-free part p / gcd(p, p') of a nonzero Fraction polynomial."""
    p = poly_trim_q(p)
    if len(p) <= 1:
        return p
    g = poly_gcd_q(p, poly_deriv_q(p))
    q, _ = poly_divmod_q(p, g)
    return q


def poly_sign_chain_q(p):
    """Build exact negated-remainder sequence for a square-free ascending Fraction polynomial."""
    s0 = poly_squarefree_part_q(p)
    if len(s0) <= 1:
        return [s0]
    chain = [s0, poly_deriv_q(s0)]
    while len(chain[-1]) > 1:
        _, r = poly_divmod_q(chain[-2], chain[-1])
        if len(r) == 1 and r[0] == 0:
            break
        chain.append([-c for c in r])
    return chain


def poly_eval_q(p, x):
    """Evaluate ascending Fraction polynomial p at rational point x via nested multiplication."""
    acc = Fraction(0)
    for c in reversed(p):
        acc = acc * x + c
    return acc


def count_sign_changes(seq):
    """Count strict sign changes in a sequence of real/Fraction values, ignoring zeros."""
    signs = [1 if v > 0 else -1 for v in seq if v != 0]
    return sum(1 for i in range(len(signs) - 1) if signs[i] != signs[i + 1])


def real_root_signs_distinct(p):
    """Count distinct positive and negative real roots of p using exact negated-remainder sign variations."""
    p = poly_trim_q(p)
    if len(p) <= 1:
        return 0, 0
    # Factor out x^k (root at 0)
    k0 = 0
    while k0 < len(p) and p[k0] == 0:
        k0 += 1
    p_nz = p[k0:]
    if len(p_nz) <= 1:
        return 0, 0
    chain = poly_sign_chain_q(p_nz)
    at_zero = [poly_eval_q(q, Fraction(0)) for q in chain]
    at_pos_inf = [q[-1] for q in chain]
    at_neg_inf = [q[-1] * (1 if (len(q) - 1) % 2 == 0 else -1) for q in chain]
    v0 = count_sign_changes(at_zero)
    v_pos = count_sign_changes(at_pos_inf)
    v_neg = count_sign_changes(at_neg_inf)
    return v0 - v_pos, v_neg - v0


def exact_root_signature_with_multiplicity(p):
    """Compute exact (pos, neg, zero) root counts with multiplicity for a real-rooted Fraction polynomial."""
    p = poly_trim_q(p)
    deg = len(p) - 1
    if deg <= 0:
        return 0, 0, 0
    zeros = 0
    while zeros < len(p) and p[zeros] == 0:
        zeros += 1
    cur = p[zeros:]
    pos_total = 0
    neg_total = 0
    # Repeated square-free peeling: each factor of multiplicity m contributes m times
    while len(cur) > 1:
        g = poly_gcd_q(cur, poly_deriv_q(cur))
        sf, _ = poly_divmod_q(cur, g)
        pos_c, neg_c = real_root_signs_distinct(sf)
        pos_total += pos_c
        neg_total += neg_c
        cur = g
    return pos_total, neg_total, zeros


class DisjointSet:
    """Path-compressed union-find structure for exact graph connectivity and orbit partitioning."""

    def __init__(self, n):
        self.parent = list(range(n))
        self.rank = [0] * n
        self.components = n

    def find(self, x):
        while self.parent[x] != x:
            self.parent[x] = self.parent[self.parent[x]]
            x = self.parent[x]
        return x

    def union(self, a, b):
        ra, rb = self.find(a), self.find(b)
        if ra == rb:
            return False
        if self.rank[ra] < self.rank[rb]:
            ra, rb = rb, ra
        self.parent[rb] = ra
        if self.rank[ra] == self.rank[rb]:
            self.rank[ra] += 1
        self.components -= 1
        return True


def graph_is_tree(n, edges):
    """Verify whether (n, edges) is a simple undirected tree on vertices 0..n-1."""
    if n < 1 or len(edges) != n - 1:
        return False
    seen = set()
    dsu = DisjointSet(n)
    for u, v in edges:
        if u == v or not (0 <= u < n and 0 <= v < n):
            return False
        e = (u, v) if u < v else (v, u)
        if e in seen:
            return False
        seen.add(e)
        if not dsu.union(u, v):
            return False
    return dsu.components == 1


def graph_degree_adj_matrix(n, edges):
    """Build the exact rational n x n degree-minus-adjacency matrix of a simple graph."""
    L = fraction_matrix_zero(n, n)
    for u, v in edges:
        L[u][u] += 1
        L[v][v] += 1
        L[u][v] -= 1
        L[v][u] -= 1
    return L


def spanning_tree_count_minor(n, edges):
    """Count labeled spanning trees via an exact rational (n-1) x (n-1) principal cofactor."""
    if n <= 1:
        return 1
    L = graph_degree_adj_matrix(n, edges)
    minor = [row[:-1] for row in L[:-1]]
    return int(fraction_matrix_det(minor))


def bipartite_check_coloring(n, edges):
    """Return a valid 2-coloring (A, B) of (n, edges), or None if an odd cycle exists."""
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    color = [-1] * n
    for start in range(n):
        if color[start] != -1:
            continue
        color[start] = 0
        stack = [start]
        while stack:
            u = stack.pop()
            for w in adj[u]:
                if color[w] == -1:
                    color[w] = 1 - color[u]
                    stack.append(w)
                elif color[w] == color[u]:
                    return None
    left = [i for i in range(n) if color[i] == 0]
    right = [i for i in range(n) if color[i] == 1]
    return left, right


def max_bipartite_matching(left_n, right_n, bi_edges):
    """Exact maximum cardinality bipartite matching via layered shortest-augmenting paths."""
    from collections import deque

    adj = [[] for _ in range(left_n)]
    for u, v in bi_edges:
        adj[u].append(v)
    pair_u = [-1] * left_n
    pair_v = [-1] * right_n
    dist = [0] * left_n
    INF = 10**9

    def bfs():
        q = deque()
        found = False
        for u in range(left_n):
            if pair_u[u] == -1:
                dist[u] = 0
                q.append(u)
            else:
                dist[u] = INF
        while q:
            u = q.popleft()
            for v in adj[u]:
                pu = pair_v[v]
                if pu == -1:
                    found = True
                elif dist[pu] == INF:
                    dist[pu] = dist[u] + 1
                    q.append(pu)
        return found

    def dfs(u):
        for v in adj[u]:
            pu = pair_v[v]
            if pu == -1 or (dist[pu] == dist[u] + 1 and dfs(pu)):
                pair_u[u] = v
                pair_v[v] = u
                return True
        dist[u] = INF
        return False

    matching = 0
    while bfs():
        for u in range(left_n):
            if pair_u[u] == -1 and dfs(u):
                matching += 1
    return matching, [(u, pair_u[u]) for u in range(left_n) if pair_u[u] != -1]


def exact_min_vertex_cover_branch(n, edges):
    """Independent exact minimum vertex cover via branching on highest-degree uncovered vertex."""
    adj = [0] * n
    for u, v in edges:
        adj[u] |= 1 << v
        adj[v] |= 1 << u
    best = [n]
    best_mask = [(1 << n) - 1]

    def solve(active_mask, chosen_mask, chosen_cnt):
        if chosen_cnt >= best[0]:
            return
        # Find active vertex of maximum active degree
        best_v = -1
        best_deg = 0
        m = active_mask
        while m:
            lsb = m & -m
            v = lsb.bit_length() - 1
            m ^= lsb
            d = (adj[v] & active_mask).bit_count()
            if d > best_deg:
                best_deg = d
                best_v = v
        if best_deg == 0:
            best[0] = chosen_cnt
            best_mask[0] = chosen_mask
            return
        # Branch 1: include best_v in cover
        solve(active_mask ^ (1 << best_v), chosen_mask | (1 << best_v), chosen_cnt + 1)
        # Branch 2: exclude best_v, so all its active neighbors must enter cover
        nbrs = adj[best_v] & active_mask
        cnt_n = nbrs.bit_count()
        if chosen_cnt + cnt_n < best[0]:
            solve(active_mask ^ (1 << best_v) ^ nbrs, chosen_mask | nbrs, chosen_cnt + cnt_n)

    solve((1 << n) - 1, 0, 0)
    return best[0], [i for i in range(n) if (best_mask[0] >> i) & 1]


def perm_compose(p, q):
    """Compose permutations (p o q)(i) = p[q[i]] on 0..n-1."""
    return tuple(p[q[i]] for i in range(len(p)))


def perm_inverse(p):
    """Invert permutation p on 0..n-1."""
    inv = [0] * len(p)
    for i, v in enumerate(p):
        inv[v] = i
    return tuple(inv)


def perm_closure(generators, degree):
    """Generate the full finite permutation group from a list of generators via BFS."""
    ident = tuple(range(degree))
    seen = {ident}
    queue = [ident]
    gens = [tuple(g) for g in generators]
    idx = 0
    while idx < len(queue):
        cur = queue[idx]
        idx += 1
        for g in gens:
            nxt = perm_compose(g, cur)
            if nxt not in seen:
                seen.add(nxt)
                queue.append(nxt)
    return queue


def perm_orbits_union_find(group_elements, degree):
    """Count orbits of a permutation group acting on 0..degree-1 via union-find."""
    dsu = DisjointSet(degree)
    for g in group_elements:
        for i, v in enumerate(g):
            dsu.union(i, v)
    return dsu.components


def perm_fixed_points(g):
    """Count fixed points of permutation g on 0..len(g)-1."""
    return sum(1 for i, v in enumerate(g) if v == i)


def dihedral_generators(m):
    """Return rotation and reflection generators of D_{2m} acting on 0..m-1."""
    rot = tuple((i + 1) % m for i in range(m))
    ref = tuple((m - i) % m for i in range(m))
    return [rot, ref]


def symmetric_generators(m):
    """Return transposition and m-cycle generators of S_m acting on 0..m-1."""
    if m <= 1:
        return [tuple(range(m))]
    swap = tuple([1, 0] + list(range(2, m)))
    cyc = tuple((i + 1) % m for i in range(m))
    return [swap, cyc]


def quaternion_regular_generators():
    """Return faithful degree-8 regular permutation generators i, j of Q_8."""
    # Order: 0:1, 1:-1, 2:i, 3:-i, 4:j, 5:-j, 6:k, 7:-k
    gen_i = (2, 3, 1, 0, 6, 7, 5, 4)
    gen_j = (4, 5, 7, 6, 1, 0, 2, 3)
    return [gen_i, gen_j]


def induced_edge_action(gens, edges):
    """Induce a permutation action on unordered edges from a vertex permutation action."""
    idx_map = {tuple(sorted(e)): i for i, e in enumerate(edges)}
    out = []
    for g in gens:
        img = tuple(idx_map[tuple(sorted((g[u], g[v])))] for u, v in edges)
        out.append(img)
    return out


def induced_coloring_action(gens, n_slots, n_colors):
    """Induce a permutation action on n_colors^n_slots colorings from a slot action."""
    total = n_colors ** n_slots
    out = []
    for g in gens:
        img = []
        for code in range(total):
            digits = []
            x = code
            for _ in range(n_slots):
                digits.append(x % n_colors)
                x //= n_colors
            new_digits = [0] * n_slots
            for i in range(n_slots):
                new_digits[g[i]] = digits[i]
            val = 0
            for d in reversed(new_digits):
                val = val * n_colors + d
            img.append(val)
        out.append(tuple(img))
    return out


def tree_leaf_code_encode(n, edges):
    """Encode a labeled tree on {0, ..., n-1} into its sequence of length n-2."""
    if n <= 2:
        return []
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    seq = []
    for _ in range(n - 2):
        leaf = min(v for v in range(n) if len(adj[v]) == 1)
        nbr = next(iter(adj[leaf]))
        seq.append(nbr)
        adj[leaf].remove(nbr)
        adj[nbr].remove(leaf)
    return seq


def tree_leaf_code_decode(n, seq):
    """Decode a sequence of length n-2 over {0, ..., n-1} into a labeled tree."""
    if n == 2:
        return [(0, 1)]
    deg = [1] * n
    for x in seq:
        deg[x] += 1
    edges = []
    for x in seq:
        leaf = min(v for v in range(n) if deg[v] == 1)
        edges.append((leaf, x) if leaf < x else (x, leaf))
        deg[leaf] -= 1
        deg[x] -= 1
    rem = [v for v in range(n) if deg[v] == 1]
    edges.append((rem[0], rem[1]))
    edges.sort()
    return edges


def iterative_diagonal_scale(A, tol=1e-11, max_iter=2000):
    """Iteratively normalize rows and columns of a nonnegative matrix to doubly stochastic form."""
    n = len(A)
    M = [[float(A[i][j]) for j in range(n)] for i in range(n)]
    r = [1.0] * n
    c = [1.0] * n
    for _ in range(max_iter):
        row_s = [sum(M[i][j] * c[j] for j in range(n)) for i in range(n)]
        if any(v <= 0.0 for v in row_s):
            return None
        r = [1.0 / v for v in row_s]
        col_s = [sum(M[i][j] * r[i] for i in range(n)) for j in range(n)]
        if any(v <= 0.0 for v in col_s):
            return None
        c = [1.0 / v for v in col_s]
        P = [[r[i] * M[i][j] * c[j] for j in range(n)] for i in range(n)]
        row_err = max(abs(sum(P[i][j] for j in range(n)) - 1.0) for i in range(n))
        col_err = max(abs(sum(P[i][j] for i in range(n)) - 1.0) for j in range(n))
        if max(row_err, col_err) < tol:
            return r, c, P
    return None


def matrix_power_fraction(A, exp):
    """Compute exact rational matrix power A^exp for integer exp >= 0 via binary exponentiation."""
    n = len(A)
    res = fraction_matrix_identity(n)
    base = [[Fraction(x) for x in row] for row in A]
    e = exp
    while e > 0:
        if e & 1:
            res = fraction_matrix_mul(res, base)
        base = fraction_matrix_mul(base, base)
        e >>= 1
    return res


def symmetric_congruence_fraction(A, S):
    """Compute exact rational congruence S^T A S."""
    return fraction_matrix_mul(fraction_matrix_transpose(S), fraction_matrix_mul(A, S))


def integer_unimodular_shear(n, i, j, k):
    """Build an n x n integer elementary shear matrix E_{ij}(k) of determinant 1."""
    M = fraction_matrix_identity(n)
    M[i][j] = Fraction(k)
    return M


def build_grid_bipartite(rows, cols):
    """Construct an exact rows x cols rectangular grid graph partitioned by parity."""
    left_map = {}
    right_map = {}
    for r in range(rows):
        for c in range(cols):
            if (r + c) % 2 == 0:
                left_map[(r, c)] = len(left_map)
            else:
                right_map[(r, c)] = len(right_map)
    bi_edges = []
    for (r, c), u in left_map.items():
        for dr, dc in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            nb = (r + dr, c + dc)
            if nb in right_map:
                bi_edges.append((u, right_map[nb]))
    return len(left_map), len(right_map), bi_edges


def build_crown_bipartite(m):
    """Construct the (m, m) crown bipartite graph K_{m,m} minus a perfect matching."""
    return m, m, [(i, j) for i in range(m) for j in range(m) if i != j]


def build_staircase_bipartite(partition):
    """Construct a staircase bipartite graph from a nonincreasing integer sequence."""
    left_n = len(partition)
    right_n = max(partition) if partition else 0
    bi_edges = [(i, j) for i, deg in enumerate(partition) for j in range(deg)]
    return left_n, right_n, bi_edges


def build_subnormal_series_check(G_elems, H_set):
    """Return True if H_set is subnormal in finite permutation group G_elems via normal-closure descent."""
    cur = set(G_elems)
    while len(cur) > len(H_set):
        # Compute normal closure of H_set inside cur
        nxt = set(H_set)
        for g in cur:
            ginv = perm_inverse(g)
            for h in H_set:
                nxt.add(perm_compose(perm_compose(g, h), ginv))
        # Close under multiplication
        nxt = set(perm_closure(list(nxt), len(next(iter(cur)))))
        if len(nxt) == len(cur):
            return False
        cur = nxt
    return cur == H_set


def verify_normal_matrix_spectral_radius(A):
    """Check whether complex matrix A commutes with its conjugate transpose (A* A == A A*)."""
    n = len(A)
    M = [[complex(A[i][j]) for j in range(n)] for i in range(n)]
    Ah = [[M[j][i].conjugate() for j in range(n)] for i in range(n)]
    for i in range(n):
        for j in range(n):
            lhs = sum(Ah[i][k] * M[k][j] for k in range(n))
            rhs = sum(M[i][k] * Ah[k][j] for k in range(n))
            if abs(lhs - rhs) > 1e-10:
                return False
    return True


def dominant_power_iteration(A, max_iter=500, tol=1e-11):
    """Compute dominant eigenpair of a primitive/irreducible nonnegative matrix via normalized power iteration."""
    n = len(A)
    M = [[float(A[i][j]) for j in range(n)] for i in range(n)]
    v = [1.0 / math.sqrt(n)] * n
    lam = 0.0
    for _ in range(max_iter):
        w = [sum(M[i][j] * v[j] for j in range(n)) for i in range(n)]
        nw = math.sqrt(sum(x * x for x in w))
        if nw <= 0.0:
            return 0.0, v
        v_next = [x / nw for x in w]
        mv = [sum(M[i][j] * v_next[j] for j in range(n)) for i in range(n)]
        lam_next = sum(v_next[i] * mv[i] for i in range(n))
        diff = math.sqrt(sum((v_next[i] - v[i]) ** 2 for i in range(n)))
        if diff < tol and abs(lam_next - lam) < tol:
            return lam_next, v_next
        v, lam = v_next, lam_next
    return lam, v


def verify_neighborhood_condition(left_n, right_n, bi_edges):
    """Exhaustively check the neighborhood condition |N(S)| >= |S| for all S <= left_n (small left_n)."""
    adj_mask = [0] * left_n
    for u, v in bi_edges:
        adj_mask[u] |= 1 << v
    for mask in range(1, 1 << left_n):
        nbr_mask = 0
        for u in range(left_n):
            if (mask >> u) & 1:
                nbr_mask |= adj_mask[u]
        if nbr_mask.bit_count() < mask.bit_count():
            return False
    return True


def verify_rectangular_det_sum(A, B):
    """Check det(A @ B) == sum_{|S|=m} det(A[:, S]) det(B[S, :]) in exact Fraction arithmetic."""
    from itertools import combinations

    m = len(A)
    n = len(A[0])
    lhs = fraction_matrix_det(fraction_matrix_mul(A, B))
    rhs = Fraction(0)
    for cols in combinations(range(n), m):
        sub_a = [[A[i][c] for c in cols] for i in range(m)]
        sub_b = [[B[c][j] for j in range(m)] for c in cols]
        rhs += fraction_matrix_det(sub_a) * fraction_matrix_det(sub_b)
    return lhs == rhs


def make_invertible_transform(n, ops):
    """Build a non-orthogonal invertible rational matrix from elementary shears and diagonal scaling."""
    S = fraction_matrix_identity(n)
    for op in ops:
        if op[0] == "shear":
            _, i, j, k = op
            S = fraction_matrix_mul(integer_unimodular_shear(n, i, j, k), S)
        elif op[0] == "scale":
            _, i, num, den = op
            D = fraction_matrix_identity(n)
            D[i][i] = Fraction(num, den)
            S = fraction_matrix_mul(D, S)
    assert fraction_matrix_det(S) != 0
    return S


def main():
    cases = [
        # 3x3 indefinite non-diagonal
        (
            [[1, 2, -1], [2, 0, 3], [-1, 3, -2]],
            [("shear", 0, 1, 2), ("shear", 2, 0, -1), ("scale", 1, 3, 2), ("shear", 1, 2, 1)],
        ),
        # 3x3 singular rank-2 symmetric (1 pos, 1 neg, 1 zero)
        (
            [[1, 2, 3], [2, 1, 3], [3, 3, 6]],
            [("shear", 0, 2, -2), ("shear", 1, 0, 3), ("scale", 2, -1, 2)],
        ),
        # 3x3 negative definite
        (
            [[-4, 1, -1], [1, -3, 1], [-1, 1, -5]],
            [("shear", 0, 1, -1), ("shear", 1, 2, 2), ("scale", 0, 2, 3)],
        ),
        # 4x4 indefinite symmetric with repeated eigenvalue 4 (mult 2), -4, and 0 (charpoly x(x-4)^2(x+4))
        (
            [[1, -1, 3, 1], [-1, 1, 1, 3], [3, 1, 1, -1], [1, 3, -1, 1]],
            [("shear", 0, 3, 2), ("shear", 2, 1, -1), ("scale", 3, 5, 2), ("shear", 1, 0, 1)],
        ),
        # 4x4 full-rank indefinite symmetric (2 pos, 2 neg)
        (
            [[0, 1, 2, 0], [1, 0, 0, -1], [2, 0, 1, 1], [0, -1, 1, -2]],
            [("shear", 3, 0, -1), ("shear", 1, 2, 2), ("scale", 2, -3, 4), ("shear", 0, 1, 1)],
        ),
    ]
    for idx, (A_int, ops) in enumerate(cases):
        A = [[Fraction(x) for x in row] for row in A_int]
        S = make_invertible_transform(len(A), ops)
        B = symmetric_congruence_fraction(A, S)
        pA = fraction_charpoly_trace(A)
        pB = fraction_charpoly_trace(B)
        sigA = exact_root_signature_with_multiplicity(pA)
        sigB = exact_root_signature_with_multiplicity(pB)
        assert sum(sigA) == len(A) and sum(sigB) == len(A), f"case {idx}: signature sum mismatch"
        assert sigA == sigB, f"case {idx}: inertia mismatch {sigA} vs {sigB}"
    print(f"OK: verified exact rational congruence inertia invariance on {len(cases)} symmetric families")


if __name__ == "__main__":
    main()
