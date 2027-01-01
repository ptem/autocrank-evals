"""Verify 2-list colorability on trees (n <= 8), even cycles, and all bipartite graphs on n <= 5 vertices."""
from itertools import combinations, product
import random


def is_bipartite(n, edges):
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    col = [-1] * n
    for s in range(n):
        if col[s] != -1:
            continue
        col[s] = 0
        q = [s]
        while q:
            u = q.pop()
            for v in adj[u]:
                if col[v] == -1:
                    col[v] = 1 - col[u]
                    q.append(v)
                elif col[v] == col[u]:
                    return False
    return True


def has_list_coloring(n, edges, lists):
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    assign = [None] * n

    def bt(v):
        if v == n:
            return True
        for c in lists[v]:
            if all(assign[u] != c for u in adj[v] if u < v):
                assign[v] = c
                if bt(v + 1):
                    return True
                assign[v] = None
        return False

    return bt(0)


rng = random.Random(202703)
palette = [1, 2, 3, 4]
pairs = list(combinations(palette, 2))

# 1. All bipartite graphs on n <= 5 under randomized 2-lists
bipartite_count = 0
for n in range(2, 6):
    all_e = list(combinations(range(n), 2))
    for mask in range(1 << len(all_e)):
        edges = [all_e[i] for i in range(len(all_e)) if mask & (1 << i)]
        if not is_bipartite(n, edges):
            continue
        bipartite_count += 1
        for _ in range(6):
            lists = [rng.choice(pairs) for _ in range(n)]
            assert has_list_coloring(n, edges, lists), f"failed n={n}, edges={edges}"

# 2. Exhaustive 4-color 2-lists on K_{2,3}
k23_edges = [(u, v) for u in (0, 1) for v in (2, 3, 4)]
for l0, l1 in product(pairs, repeat=2):
    for l2, l3, l4 in product(pairs, repeat=3):
        assert has_list_coloring(5, k23_edges, [l0, l1, l2, l3, l4])

# 3. Even cycles C_6, C_8, C_10 and random trees on n = 6, 7, 8
for n in (6, 8, 10):
    cyc = [(i, (i + 1) % n) for i in range(n)]
    for _ in range(30):
        lists = [rng.choice(pairs) for _ in range(n)]
        assert has_list_coloring(n, cyc, lists)

tree_count = 0
for n in (6, 7, 8):
    for _ in range(25):
        tree_edges = [(rng.randrange(i), i) for i in range(1, n)]
        lists = [rng.choice(pairs) for _ in range(n)]
        assert has_list_coloring(n, tree_edges, lists)
        tree_count += 1

print(f"PASS: verified 2-list colorability on {bipartite_count} bipartite graphs (n<=5), exhaustive K_2,3, {tree_count} trees (n<=8), and even cycles")
