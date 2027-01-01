"""Exhaustive check that every simple graph on n <= 5 vertices with an odd closed walk contains an odd cycle."""
from itertools import combinations


def has_odd_cycle(n, edges):
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    # A graph has an odd cycle iff it is NOT bipartite
    color = [-1] * n
    for s in range(n):
        if color[s] != -1:
            continue
        color[s] = 0
        stack = [s]
        while stack:
            u = stack.pop()
            for v in adj[u]:
                if color[v] == -1:
                    color[v] = 1 - color[u]
                    stack.append(v)
                elif color[v] == color[u]:
                    return True
    return False


def has_odd_closed_walk(n, edges):
    # Matrix power A^k has nonzero diagonal entry for some odd k <= n iff odd closed walk exists
    A = [[0] * n for _ in range(n)]
    for u, v in edges:
        A[u][v] = 1
        A[v][u] = 1
    M = [[1 if i == j else 0 for j in range(n)] for i in range(n)]
    for k in range(1, n + 2):
        M = [[sum(M[i][t] * A[t][j] for t in range(n)) for j in range(n)] for i in range(n)]
        if k % 2 == 1 and any(M[i][i] > 0 for i in range(n)):
            return True
    return False


checked = 0
for n in range(1, 6):
    all_e = list(combinations(range(n), 2))
    m = len(all_e)
    for mask in range(1 << m):
        edges = [all_e[i] for i in range(m) if mask & (1 << i)]
        assert has_odd_closed_walk(n, edges) == has_odd_cycle(n, edges), f"mismatch at n={n}"
        checked += 1

print(f"PASS: verified odd closed walk <=> odd cycle across all {checked} labeled graphs on n <= 5")
