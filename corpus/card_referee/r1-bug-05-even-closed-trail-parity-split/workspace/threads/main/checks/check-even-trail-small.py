"""Exhaustive test of even closed trails vs even cycles on all simple graphs with n <= 4 plus structured families."""
from itertools import combinations


def has_even_cycle(n, edges):
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    # Search simple cycles of even length >= 4
    def dfs(start, cur, depth, visited):
        for nxt in adj[cur]:
            if nxt == start and depth >= 4 and depth % 2 == 0:
                return True
            if nxt > start and nxt not in visited:
                visited.add(nxt)
                if dfs(start, nxt, depth + 1, visited):
                    return True
                visited.remove(nxt)
        return False

    return any(dfs(s, s, 1, {s}) for s in range(n))


def has_pos_even_closed_trail(n, edges):
    adj = [[] for _ in range(n)]
    for idx, (u, v) in enumerate(edges):
        adj[u].append((v, idx))
        adj[v].append((u, idx))

    def dfs(start, cur, length, used_mask):
        if cur == start and length >= 2 and length % 2 == 0:
            return True
        for nxt, idx in adj[cur]:
            if not (used_mask & (1 << idx)):
                if dfs(start, nxt, length + 1, used_mask | (1 << idx)):
                    return True
        return False

    return any(dfs(s, s, 0, 0) for s in range(n))


checked = 0
for n in range(1, 5):
    all_e = list(combinations(range(n), 2))
    m = len(all_e)
    for mask in range(1 << m):
        edges = [all_e[i] for i in range(m) if mask & (1 << i)]
        if has_pos_even_closed_trail(n, edges):
            assert has_even_cycle(n, edges), f"failed at n={n}, edges={edges}"
        checked += 1

# Also check complete graphs K_4, K_5, K_6
for n in (4, 5, 6):
    edges = list(combinations(range(n), 2))
    assert has_even_cycle(n, edges)

print(f"PASS: verified all {checked} labeled graphs on n <= 4 plus complete graphs K_4..K_6")
