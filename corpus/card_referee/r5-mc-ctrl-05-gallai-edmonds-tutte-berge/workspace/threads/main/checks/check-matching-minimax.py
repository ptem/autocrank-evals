"""Falsification search for the minimax matching identity nu(G) = (1/2) min_S (|V| + |S| - odd(G - S))."""
import random


def max_matching_size(n: int, edges: list[tuple[int, int]]) -> int:
    # Exact DP over bitmasks for n <= 12
    adj = [0] * n
    for u, v in edges:
        adj[u] |= 1 << v
        adj[v] |= 1 << u
    dp = [0] * (1 << n)
    for mask in range(1, 1 << n):
        lsb = mask & -mask
        u = lsb.bit_length() - 1
        rest = mask ^ lsb
        best = dp[rest]
        nbrs = adj[u] & rest
        while nbrs:
            nb = nbrs & -nbrs
            val = 1 + dp[rest ^ nb]
            if val > best:
                best = val
            nbrs ^= nb
        dp[mask] = best
    return dp[(1 << n) - 1]


def odd_components(n: int, adj: list[list[int]], removed_mask: int) -> int:
    seen = removed_mask
    odds = 0
    for start in range(n):
        if (seen >> start) & 1:
            continue
        stack = [start]
        seen |= 1 << start
        cnt = 0
        while stack:
            u = stack.pop()
            cnt += 1
            for v in adj[u]:
                if not ((seen >> v) & 1):
                    seen |= 1 << v
                    stack.append(v)
        if cnt & 1:
            odds += 1
    return odds


def check_graph(n: int, edges: list[tuple[int, int]]) -> None:
    nu = max_matching_size(n, edges)
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    best_rhs = n
    for s_mask in range(1 << n):
        s_sz = s_mask.bit_count()
        o_cnt = odd_components(n, adj, s_mask)
        val = (n + s_sz - o_cnt) // 2
        if val < best_rhs:
            best_rhs = val
    assert nu == best_rhs, f"Mismatch: nu={nu} != rhs={best_rhs} for n={n}, edges={edges}"


def main() -> None:
    rng = random.Random(2027)
    # Boundary and structured graphs: empty, isolated vertices, odd clique K_5, K_{3,5}, Petersen, blossoms
    check_graph(0, [])
    check_graph(5, [])
    check_graph(5, [(u, v) for u in range(5) for v in range(u + 1, 5)])
    check_graph(8, [(u, v) for u in range(3) for v in range(3, 8)])
    petersen = [(i, (i + 1) % 5) for i in range(5)] + [(5 + i, 5 + (i + 2) % 5) for i in range(5)] + [(i, 5 + i) for i in range(5)]
    check_graph(10, petersen)
    blossom = [(0, 1), (1, 2), (2, 0), (2, 3), (3, 4), (4, 5), (5, 3), (3, 6), (6, 7), (7, 8), (8, 6)]
    check_graph(9, blossom)
    tested = 6
    for n in range(1, 11):
        for _ in range(5):
            p = rng.uniform(0.15, 0.7)
            edges = [(u, v) for u in range(n) for v in range(u + 1, n) if rng.random() < p]
            check_graph(n, edges)
            tested += 1
    print(f"PASS: verified exact matching minimax identity across {tested} graphs (empty, isolated, cliques, bipartite, Petersen, blossoms, and random).")


if __name__ == "__main__":
    main()
