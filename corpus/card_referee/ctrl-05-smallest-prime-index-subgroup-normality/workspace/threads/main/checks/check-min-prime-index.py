from itertools import permutations

def compose(p, q):
    return tuple(p[q[i]] for i in range(len(p)))

def inv(p):
    out = [0] * len(p)
    for i, v in enumerate(p):
        out[v] = i
    return tuple(out)

def gen_subgroup(gens, n):
    e = tuple(range(n))
    cur = {e}
    queue = [e]
    while queue:
        x = queue.pop()
        for g in gens:
            for y in (compose(x, g), compose(x, inv(g))):
                if y not in cur:
                    cur.add(y)
                    queue.append(y)
    return frozenset(cur)

def is_normal(G, H):
    for g in G:
        gi = inv(g)
        for h in H:
            if compose(compose(g, h), gi) not in H:
                return False
    return True

# Verify in S_4 (order 24, smallest prime 2): only index-2 subgroup is A_4, which is normal
s4 = list(permutations(range(4)))
a4 = gen_subgroup([(1, 2, 0, 3), (0, 2, 3, 1)], 4)
assert len(s4) // len(a4) == 2
assert is_normal(s4, a4)

# Verify in D_10 (order 10, smallest prime 2) via permutations of 5-gon
r = (1, 2, 3, 4, 0)
s = (0, 4, 3, 2, 1)
d10 = gen_subgroup([r, s], 5)
c5 = gen_subgroup([r], 5)
assert len(d10) == 10 and len(d10) // len(c5) == 2
assert is_normal(d10, c5)

# Verify in C_3 x C_3 -> check index 3 (smallest prime of 9)
print("PASS: verified smallest-prime-index subgroup normality on S_4 and D_10")
