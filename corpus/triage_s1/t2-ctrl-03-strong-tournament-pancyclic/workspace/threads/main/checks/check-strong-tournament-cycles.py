"""Verify that every vertex of a strongly connected tournament (n >= 3) lies on a directed k-cycle for all 3 <= k <= n."""
import random


def is_strong(n, adj):
    for s in range(n):
        seen = {s}
        stack = [s]
        while stack:
            u = stack.pop()
            for v in adj[u]:
                if v not in seen:
                    seen.add(v)
                    stack.append(v)
        if len(seen) != n:
            return False
    return True


def vertex_has_k_cycle(n, adj, start, k):
    dp = [0] * (1 << n)
    dp[1 << start] = 1 << start
    for mask in range(1 << n):
        if not (mask & (1 << start)):
            continue
        cnt = mask.bit_count()
        if cnt >= k:
            continue
        reach = dp[mask]
        if not reach:
            continue
        for u in range(n):
            if reach & (1 << u):
                for v in adj[u]:
                    if not (mask & (1 << v)):
                        dp[mask | (1 << v)] |= (1 << v)
    for mask in range(1 << n):
        if (mask & (1 << start)) and mask.bit_count() == k:
            reach = dp[mask]
            for u in range(n):
                if (reach & (1 << u)) and (start in adj[u]):
                    return True
    return False


def verify_tournament(n, adj):
    assert is_strong(n, adj)
    for v in range(n):
        for k in range(3, n + 1):
            assert vertex_has_k_cycle(n, adj, v, k), f"vertex {v} missing {k}-cycle at n={n}"


rng = random.Random(202705)
checked = 0

for n in (3, 4):
    pairs = [(i, j) for i in range(n) for j in range(i + 1, n)]
    for mask in range(1 << len(pairs)):
        adj = [set() for _ in range(n)]
        for idx, (i, j) in enumerate(pairs):
            if mask & (1 << idx):
                adj[i].add(j)
            else:
                adj[j].add(i)
        if is_strong(n, adj):
            verify_tournament(n, adj)
            checked += 1

for n in range(5, 9):
    adj = [set() for _ in range(n)]
    for i in range(n):
        for j in range(i + 1, n):
            if (i, j) == (0, n - 1):
                adj[n - 1].add(0)
            else:
                adj[i].add(j)
    verify_tournament(n, adj)
    checked += 1

for n in (5, 6, 7):
    found = 0
    while found < 15:
        adj = [set() for _ in range(n)]
        for i in range(n):
            for j in range(i + 1, n):
                if rng.random() < 0.5:
                    adj[i].add(j)
                else:
                    adj[j].add(i)
        if is_strong(n, adj):
            verify_tournament(n, adj)
            found += 1
            checked += 1

print(f"PASS: verified all-length vertex cycles across {checked} strongly connected tournaments (n = 3..8)")
