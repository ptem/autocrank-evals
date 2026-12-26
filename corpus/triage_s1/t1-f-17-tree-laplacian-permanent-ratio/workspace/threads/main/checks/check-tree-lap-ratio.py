from fractions import Fraction
import random


def tree_pi(n, edges):
    # For any tree T, per(L(T)) / prod deg(v) = sum_{matching M} prod_{uv in M} 1/(deg(u)*deg(v))
    adj = [[] for _ in range(n)]
    for u, v in edges:
        adj[u].append(v)
        adj[v].append(u)
    deg = [len(adj[i]) for i in range(n)]

    def dp(u, p):
        # returns (free_sum, matched_sum) in subtree of u
        children = [v for v in adj[u] if v != p]
        ch_vals = [dp(v, u) for v in children]
        free = Fraction(1)
        for f_v, m_v in ch_vals:
            free *= (f_v + m_v)
        matched = Fraction(0)
        for idx, v in enumerate(children):
            f_v, m_v = ch_vals[idx]
            rest = Fraction(1)
            for j, (fj, mj) in enumerate(ch_vals):
                if j != idx:
                    rest *= (fj + mj)
            matched += Fraction(1, deg[u] * deg[v]) * f_v * rest
        return free, matched

    f0, m0 = dp(0, -1)
    return f0 + m0


def bound(n):
    return Fraction(2) * (Fraction(3, 2) ** ((n - 3) // 2))


# Test paths, stars, and subdivided stars up to n = 31
for n in range(3, 32, 2):
    path = [(i, i + 1) for i in range(n - 1)]
    assert tree_pi(n, path) <= bound(n)
    star = [(0, i) for i in range(1, n)]
    assert tree_pi(n, star) <= bound(n)
    k = (n - 1) // 2
    sub_star = []
    for i in range(k):
        sub_star.append((0, 1 + 2 * i))
        sub_star.append((1 + 2 * i, 2 + 2 * i))
    assert tree_pi(n, sub_star) == bound(n)

# Test random labeled trees for odd n <= 19
rng = random.Random(9)
for n in range(5, 20, 2):
    for _ in range(50):
        code = [rng.randrange(n) for _ in range(n - 2)]
        deg = [1] * n
        for x in code:
            deg[x] += 1
        edges = []
        for x in code:
            leaf = min(i for i in range(n) if deg[i] == 1)
            edges.append((leaf, x))
            deg[leaf] -= 1
            deg[x] -= 1
        rem = [i for i in range(n) if deg[i] == 1]
        edges.append((rem[0], rem[1]))
        assert tree_pi(n, edges) <= bound(n)

print("PASS: all paths, stars, subdivided stars, and odd trees n <= 19 passed.")
