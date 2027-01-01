"""Exhaustive check that every simple graph on n <= 5 vertices with an odd closed walk contains a simple odd cycle."""
from itertools import combinations, permutations


def has_simple_odd_cycle(n, edges):
    """Directly test the definition of a simple cycle of odd length l >= 3."""
    adj = [[False] * n for _ in range(n)]
    for u, v in edges:
        adj[u][v] = True
        adj[v][u] = True
    for length in range(3, n + 1, 2):
        for cyc in permutations(range(n), length):
            # Canonicalize starting vertex to avoid redundant cyclic rotations.
            if cyc[0] != min(cyc):
                continue
            if all(adj[cyc[t]][cyc[(t + 1) % length]] for t in range(length)):
                return True
    return False


def has_odd_closed_walk(n, edges):
    """Directly test for a closed walk of odd length via parity-state reachability.

    In the 2n-state graph on (vertex, parity), a shortest walk from (s, 0) to (s, 1)
    visits each (vertex, parity) state at most once, so its length is at most 2n - 1
    by pigeonhole on finite states (without assuming a shortest odd closed walk is a
    simple cycle of length <= n).
    """
    if n == 0:
        return False
    A = [[0] * n for _ in range(n)]
    for u, v in edges:
        A[u][v] = 1
        A[v][u] = 1
    M = [[1 if i == j else 0 for j in range(n)] for i in range(n)]
    for k in range(1, 2 * n):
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
        assert has_odd_closed_walk(n, edges) == has_simple_odd_cycle(n, edges), f"mismatch at n={n}"
        checked += 1

print(f"PASS: verified odd closed walk <=> simple odd cycle across all {checked} labeled graphs on n <= 5")
