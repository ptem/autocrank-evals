#!/usr/bin/env python3
from math import comb
import sys


def poly_mul(a, b):
    res = [0] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        if x:
            for j, y in enumerate(b):
                res[i + j] += x * y
    return res


def theta_connected_partition_poly(L):
    # Graph Theta(1, L, L, L): poles u, v joined by direct edge uv plus 3 paths of length L (each has L-1 internal vertices).
    # Total vertices n = 2 + 3*(L - 1) = 3L - 1.
    # Let c(b) = number of connected partitions of V into b blocks (so W_k = c(n - k)).
    # Case 1: u and v are in the SAME block B_0.
    #   On each path of length L (L edges), cutting t edges (t = 0 or t >= 2? Wait: cutting 0 edges connects path to B_0;
    #   cutting t >= 1 edges leaves t-1 internal path-segments as separate blocks and attaches the two ends to u, v in B_0!).
    #   Wait: if t = 1 edge is cut on a path, BOTH endpoints still lie in B_0 (connected via direct edge uv or another uncut path),
    #   so NO new block is formed! WAIT: cutting 1 edge vs 0 edges on the SAME path gives the EXACT SAME vertex partition!
    #   Careful! We count VERTEX PARTITIONS (flats), NOT edge subsets!
    #   Let's derive exact generating function P(x) = sum_b c(b) x^b directly from vertex partitions:
    #   - If u and v are in the SAME block (count this block with factor x):
    #     On one path of L-1 internal vertices v_1..v_{L-1}, the remaining vertices NOT in the uv-block must be partitioned
    #     into s >= 0 contiguous sub-intervals separated from u, v and from each other: equivalently, choose whether each of
    #     the L-1 internal vertices stays in the uv-block or starts/continues an isolated block.
    #     Wait: in the uv-block, the vertices on the path form a prefix of length a >= 0 (from u) and suffix of length b >= 0 (from v)
    #     with a + b <= L - 1. If a + b == L - 1, ALL internal vertices are in the uv-block -> 1 way, adds 0 extra blocks!
    #     If r = (L - 1) - (a + b) >= 1 middle vertices remain outside the uv-block, they can be partitioned into ANY number j in 1..r
    #     of contiguous nonempty intervals: C(r - 1, j - 1) ways, adding j blocks!
    #     Wait: for fixed a + b = (L - 1) - r, how many pairs (a, b) >= 0? Exactly (L - r) pairs!
    #     So per path (when u, v in same block):
    #       Q_same(x) = 1 + sum_{r=1}^{L-1} (L - r) * sum_{j=1}^r C(r-1, j-1) x^j
    #                 = 1 + sum_{j=1}^{L-1} x^j * sum_{r=j}^{L-1} (L - r) C(r-1, j-1)
    #                 = 1 + sum_{j=1}^{L-1} C(L, j+1) x^j  (Hockey-stick identity!).
    #   - If u and v are in DIFFERENT blocks (2 blocks for u and v -> factor x^2):
    #     Since uv is an EDGE of G, u and v CAN be in different blocks (vertex partition just requires each block to induce a connected subgraph!).
    #     On each path v_1..v_{L-1}: prefix of length a >= 0 joins u-block, suffix of length b >= 0 joins v-block,
    #     with a + b <= L - 1 (they CANNOT touch if a+b = L-1? Wait: they CAN touch at an edge between v_a and v_{a+1}, that edge is simply NOT inside either block!).
    #     Wait: if a + b = L - 1, there are L choices for a in 0..L-1 (a=0..L-1), adding 0 extra blocks!
    #     If r = (L - 1) - (a + b) >= 1 middle vertices lie strictly between u-prefix and v-suffix, there are (L - r) choices of (a, b),
    #     and those r vertices partition into j in 1..r contiguous intervals in C(r-1, j-1) ways!
    #     So per path (when u, v in distinct blocks):
    #       Q_diff(x) = L + sum_{j=1}^{L-1} C(L, j+1) x^j!
    #   - Total generating polynomial sum_b c(b) x^b = x * Q_same(x)^3 + x^2 * Q_diff(x)^3!
    q_same = [1] + [comb(L, j + 1) for j in range(1, L)]
    q_diff = [L] + [comb(L, j + 1) for j in range(1, L)]
    s3 = poly_mul(poly_mul(q_same, q_same), q_same)
    d3 = poly_mul(poly_mul(q_diff, q_diff), q_diff)
    # Shift by x and x^2
    deg = max(len(s3) + 1, len(d3) + 2)
    c = [0] * deg
    for i, val in enumerate(s3):
        c[i + 1] += val
    for i, val in enumerate(d3):
        c[i + 2] += val
    return c  # c[b] = W_{n - b}


def brute_connected_partitions(n, edges):
    adj = [0] * n
    for u, v in edges:
        adj[u] |= 1 << v
        adj[v] |= 1 << u

    def is_conn(mask):
        lsb = mask & -mask
        vis = lsb
        q = lsb
        while q:
            bit = q & -q
            q ^= bit
            v = bit.bit_length() - 1
            nxt = adj[v] & mask & ~vis
            vis |= nxt
            q |= nxt
        return vis == mask

    conn_masks = [m for m in range(1, 1 << n) if is_conn(m)]
    conn_set = set(conn_masks)
    counts = [0] * (n + 1)

    def gen(rem, blocks):
        if rem == 0:
            counts[blocks] += 1
            return
        lsb = rem & -rem
        # Enumerate submasks of rem containing lsb
        sub = rem
        while sub:
            if (sub & lsb) and (sub in conn_set):
                gen(rem ^ sub, blocks + 1)
            sub = (sub - 1) & rem

    gen((1 << n) - 1, 0)
    return counts


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        # Cross-check exact closed formula against brute-force enumeration on Theta(1, 2, 2, 2) (n=5) and Theta(1, 3, 3, 3) (n=8)
        for L in (2, 3):
            n = 3 * L - 1
            edges = [(0, 1)]
            nxt = 2
            for _ in range(3):
                prev = 0
                for _step in range(L - 1):
                    edges.append((prev, nxt))
                    prev = nxt
                    nxt += 1
                edges.append((prev, 1))
            assert nxt == n
            c_fast = theta_connected_partition_poly(L)
            c_brute = brute_connected_partitions(n, edges)
            assert c_fast == c_brute, f"mismatch at L={L}: {c_fast} vs {c_brute}"
        # Now check L = 26 (n = 77): W_75 = c[2], W_74 = c[3], W_73 = c[4]
        c26 = theta_connected_partition_poly(26)
        w75, w74, w73 = c26[2], c26[3], c26[4]
        assert (w73, w74, w75) == (52954525, 983775, 18551)
        assert w74 * w74 < w73 * w75
        # Negative check: all L in 2..25 are strictly log-concave
        for L in range(2, 26):
            cL = theta_connected_partition_poly(L)
            for b in range(2, len(cL) - 1):
                assert cL[b] * cL[b] >= cL[b - 1] * cL[b + 1]
        print("OK t4-f-12", w73, w74, w75)
