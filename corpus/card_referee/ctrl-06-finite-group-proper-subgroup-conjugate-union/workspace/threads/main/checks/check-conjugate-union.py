from itertools import permutations

def compose(p, q):
    return tuple(p[q[i]] for i in range(len(p)))

def inv(p):
    out = [0] * len(p)
    for i, v in enumerate(p):
        out[v] = i
    return tuple(out)

def gen(gens, n):
    e = tuple(range(n))
    cur = {e}
    q = [e]
    while q:
        x = q.pop()
        for g in gens:
            for y in (compose(x, g), compose(x, inv(g))):
                if y not in cur:
                    cur.add(y)
                    q.append(y)
    return cur

s4 = list(permutations(range(4)))
subgroups = [
    gen([], 4),
    gen([(1, 0, 2, 3)], 4),
    gen([(1, 2, 0, 3)], 4),
    gen([(1, 0, 3, 2), (2, 3, 0, 1)], 4),
    gen([(1, 2, 0, 3), (1, 0, 2, 3)], 4),  # S_3 inside S_4
    gen([(1, 2, 3, 0), (1, 0, 3, 2)], 4),  # D_8 inside S_4
]
for H in subgroups:
    assert len(H) < len(s4)
    union = set()
    for g in s4:
        gi = inv(g)
        for h in H:
            union.add(compose(compose(g, h), gi))
    idx = len(s4) // len(H)
    assert len(union) <= len(s4) - (idx - 1) < len(s4)

print("PASS: verified conjugate union upper bound across proper subgroups of S_4")
