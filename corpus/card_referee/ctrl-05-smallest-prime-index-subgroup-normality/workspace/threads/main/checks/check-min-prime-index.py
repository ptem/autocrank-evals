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


def is_normal_affine(G, H, mul, inv_fn):
    for g in G:
        gi = inv_fn(g)
        for h in H:
            if mul(mul(g, h), gi) not in H:
                return False
    return True


# 1. Even smallest prime p = 2: S_4 (order 24, index-2 subgroup A_4) and D_10 (order 10, index-2 C_5)
s4 = list(permutations(range(4)))
a4 = gen_subgroup([(1, 2, 0, 3), (0, 2, 3, 1)], 4)
assert len(s4) == 24 and len(s4) // len(a4) == 2
assert is_normal(s4, a4)

r = (1, 2, 3, 4, 0)
s = (0, 4, 3, 2, 1)
d10 = gen_subgroup([r, s], 5)
c5 = gen_subgroup([r], 5)
assert len(d10) == 10 and len(d10) // len(c5) == 2
assert is_normal(d10, c5)

# 2. Odd smallest prime p = 3: non-abelian Frobenius group C_7 rtimes C_3 of order 21
# Elements are (a, b) with a in Z/7Z, b in {1, 2, 4} (order-3 subgroup of (Z/7Z)*),
# group law (a1, b1)*(a2, b2) = ((a1 + b1*a2) mod 7, (b1*b2) mod 7).
def mul_aff(mod_q):
    def _m(x, y):
        return ((x[0] + x[1] * y[0]) % mod_q, (x[1] * y[1]) % mod_q)
    return _m

def inv_aff(mod_q):
    def _i(x):
        bi = pow(x[1], -1, mod_q)
        return ((-bi * x[0]) % mod_q, bi)
    return _i

f21 = [(a, b) for a in range(7) for b in (1, 2, 4)]
n7 = {(a, 1) for a in range(7)}  # index 3 = smallest prime factor of 21
h3 = {(0, b) for b in (1, 2, 4)}  # index 7 > 3 (larger prime index)
assert len(f21) == 21 and len(f21) // len(n7) == 3
assert is_normal_affine(f21, n7, mul_aff(7), inv_aff(7))
assert not is_normal_affine(f21, h3, mul_aff(7), inv_aff(7))

# 3. Odd smallest prime p = 5: non-abelian Frobenius group C_11 rtimes C_5 of order 55
# Multiplicative subgroup of order 5 in (Z/11Z)* is {1, 3, 9, 5, 4}.
b5 = (1, 3, 9, 5, 4)
f55 = [(a, b) for a in range(11) for b in b5]
n11 = {(a, 1) for a in range(11)}  # index 5 = smallest prime factor of 55
h5 = {(0, b) for b in b5}  # index 11 > 5 (larger prime index)
assert len(f55) == 55 and len(f55) // len(n11) == 5
assert is_normal_affine(f55, n11, mul_aff(11), inv_aff(11))
assert not is_normal_affine(f55, h5, mul_aff(11), inv_aff(11))

# 4. Sharpness check in S_3: index 3 > 2 subgroup <(0 1)> is not normal
s3 = list(permutations(range(3)))
c2_s3 = gen_subgroup([(1, 0, 2)], 3)
assert len(s3) // len(c2_s3) == 3 and not is_normal(s3, c2_s3)

print("PASS: verified smallest-prime-index normality for p=2,3,5 (non-abelian) and larger-prime counterexamples")
