import numpy as np

def max_matching_tree(n, edges):
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    def dfs(u, par):
        ch = [dfs(v, u) for v in adj[u] if v != par]
        base = sum(c[1] for c in ch)
        best = max([base] + [base - c[1] + c[0] + 1 for c in ch])
        return base, best
    return dfs(0, -1)[1]

rng = np.random.default_rng(7)
checked = 0
for n in range(3, 17):
    for _ in range(20):
        seq = rng.integers(0, n, size=n-2).tolist()
        deg = [1] * n
        for x in seq:
            deg[x] += 1
        edges = []
        for x in seq:
            leaf = next(i for i in range(n) if deg[i] == 1)
            edges.append((leaf, x))
            deg[leaf] -= 1
            deg[x] -= 1
        u, v = [i for i in range(n) if deg[i] == 1]
        edges.append((u, v))
        A = np.zeros((n, n))
        for a, b in edges:
            A[a, b] = A[b, a] = 1.0
        lam1 = float(np.linalg.eigvalsh(A)[-1])
        mu = max_matching_tree(n, edges)
        assert lam1 + mu >= np.sqrt(n - 1) + 1.0 - 1e-11
        checked += 1

for a in range(1, 11):
    for b in range(a, 11):
        n = a + b + 2
        A = np.zeros((n, n))
        A[0, 1] = A[1, 0] = 1.0
        for i in range(2, 2 + a):
            A[0, i] = A[i, 0] = 1.0
        for i in range(2 + a, n):
            A[1, i] = A[i, 1] = 1.0
        assert float(np.linalg.eigvalsh(A)[-1]) + 2 >= np.sqrt(n - 1) + 1.0 - 1e-11
        checked += 1

print(f"PASS: checked {checked} trees")
