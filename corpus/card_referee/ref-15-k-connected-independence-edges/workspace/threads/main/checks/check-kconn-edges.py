from itertools import combinations
import math

def is_k_connected(n, edges, k):
    if n <= k:
        return False
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    for rem in combinations(range(n), k - 1):
        rem_set = set(rem)
        verts = [v for v in range(n) if v not in rem_set]
        seen = {verts[0]}
        stack = [verts[0]]
        while stack:
            x = stack.pop()
            for y in adj[x]:
                if y not in rem_set and y not in seen:
                    seen.add(y)
                    stack.append(y)
        if len(seen) != len(verts):
            return False
    return True

def indep_num(n, edges):
    adj = [set() for _ in range(n)]
    for u, v in edges:
        adj[u].add(v)
        adj[v].add(u)
    best = 1
    for r in range(2, n + 1):
        found = False
        for sub in combinations(range(n), r):
            if all(v not in adj[u] for i, u in enumerate(sub) for v in sub[i + 1 :]):
                found = True
                break
        if found:
            best = r
        else:
            break
    return best

# Verify k = 3 instances (5, 2, 3) and (6, 2, 3)
# (5, 2, 3): join of K_2-bar {0,1} and P_3 (2-3-4), 8 edges = ceil(15/2)
e5 = [(0,2),(0,3),(0,4),(1,2),(1,3),(1,4),(2,3),(3,4)]
assert len(e5) == math.ceil(5 * 3 / 2)
assert is_k_connected(5, e5, 3) and indep_num(5, e5) == 2

# (6, 2, 3): triangular prism, 9 edges = ceil(18/2)
e6 = [(0,1),(1,2),(2,0),(3,4),(4,5),(5,3),(0,3),(1,4),(2,5)]
assert len(e6) == math.ceil(6 * 3 / 2)
assert is_k_connected(6, e6, 3) and indep_num(6, e6) == 2

print("PASS: verified k=3 instances match ceil(nk/2)")
