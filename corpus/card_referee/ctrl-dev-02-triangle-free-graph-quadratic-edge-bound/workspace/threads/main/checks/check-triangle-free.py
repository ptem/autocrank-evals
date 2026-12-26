from itertools import combinations

def has_triangle(n, adj):
    for a, b, c in combinations(range(n), 3):
        if b in adj[a] and c in adj[a] and c in adj[b]:
            return True
    return False

# Exhaustive check for n = 1..5
for n in range(1, 6):
    all_edges = list(combinations(range(n), 2))
    max_e = 0
    for mask in range(1 << len(all_edges)):
        adj = [set() for _ in range(n)]
        ec = 0
        for idx, (u, v) in enumerate(all_edges):
            if (mask >> idx) & 1:
                adj[u].add(v)
                adj[v].add(u)
                ec += 1
        if not has_triangle(n, adj):
            assert ec <= (n * n) // 4
            if ec > max_e:
                max_e = ec
    assert max_e == (n * n) // 4

print("PASS: exhaustively verified triangle-free bound and tightness for n=1..5")
