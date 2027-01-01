"""Exact falsification check for the bipartite left-saturating matching neighborhood criterion."""
from collections import deque


def max_matching_size(left_n, right_n, bi_edges):
    """Exact maximum bipartite matching cardinality via shortest augmenting paths."""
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

    matched = 0
    while bfs():
        for u in range(left_n):
            if pair_u[u] == -1 and dfs(u):
                matched += 1
    return matched


def satisfies_neighborhood_condition(left_n, bi_edges):
    """Exhaustively check |N(S)| >= |S| for all subsets S <= {0, ..., left_n - 1}."""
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


def main():
    # Diverse positive (tight-subset and strictly-slack) and negative bipartite instances
    instances = [
        # Strictly slack: every nonempty proper S has |N(S)| >= |S| + 1
        ("crown_5", 5, 5, [(i, j) for i in range(5) for j in range(5) if i != j], True),
        # Tight proper subset S_0 = {0, 1} with |N(S_0)| = 2
        ("tight_split_6", 6, 6, [
            (0, 0), (0, 1), (1, 0), (1, 1),
            (2, 1), (2, 2), (2, 3), (3, 2), (3, 4), (4, 3), (4, 5), (5, 4), (5, 5),
        ], True),
        # Asymmetric saturable (|A| = 7 < |B| = 9)
        ("asym_7x9_ok", 7, 9, [
            (0, 0), (0, 1), (1, 1), (1, 2), (2, 0), (2, 3), (3, 3), (3, 4),
            (4, 4), (4, 5), (4, 6), (5, 6), (5, 7), (6, 7), (6, 8), (6, 2),
        ], True),
        # Unsatisfiable: {0, 1, 2} has only 2 neighbors {0, 1}
        ("violated_triple", 5, 6, [
            (0, 0), (0, 1), (1, 0), (1, 1), (2, 0), (2, 1),
            (3, 2), (3, 3), (4, 4), (4, 5),
        ], False),
        # Unsatisfiable subtle: every left vertex has deg >= 2, yet {0,1,2,3} has only 3 neighbors
        ("violated_4_of_6", 6, 7, [
            (0, 0), (0, 1), (1, 1), (1, 2), (2, 0), (2, 2), (3, 0), (3, 1), (3, 2),
            (4, 3), (4, 4), (5, 5), (5, 6),
        ], False),
    ]
    for name, ln, rn, edges, expected in instances:
        cond = satisfies_neighborhood_condition(ln, edges)
        has_sat = max_matching_size(ln, rn, edges) == ln
        assert cond == expected, f"{name}: cond={cond} != expected={expected}"
        assert cond == has_sat, f"{name}: criterion mismatch cond={cond} vs saturable={has_sat}"
    print(f"OK: verified neighborhood equivalence across {len(instances)} positive and negative bipartite graphs")


if __name__ == "__main__":
    main()
