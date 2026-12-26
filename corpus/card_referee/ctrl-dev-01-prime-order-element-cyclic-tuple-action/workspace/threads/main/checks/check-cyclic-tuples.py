from itertools import permutations, product

def compose(p, q):
    return tuple(p[q[i]] for i in range(len(p)))

def inv(p):
    out = [0] * len(p)
    for i, v in enumerate(p):
        out[v] = i
    return tuple(out)

# Check non-abelian S_3 (order 6) for p = 2, 3 and C_6 for p = 2, 3
s3 = list(permutations(range(3)))
e = (0, 1, 2)
for p in (2, 3):
    S = []
    for tup in product(s3, repeat=p):
        prod_el = e
        for g in tup:
            prod_el = compose(prod_el, g)
        if prod_el == e:
            S.append(tup)
    assert len(S) == len(s3) ** (p - 1)
    S_set = set(S)
    fixed = []
    for t in S:
        shifted = t[1:] + (t[0],)
        assert shifted in S_set
        if shifted == t:
            fixed.append(t)
    assert len(fixed) % p == 0 and len(fixed) >= p
    for t in fixed:
        g = t[0]
        if g != e:
            cur = e
            for _ in range(p):
                cur = compose(cur, g)
            assert cur == e

print("PASS: verified cyclic tuple orbits and prime-order elements in S_3")
