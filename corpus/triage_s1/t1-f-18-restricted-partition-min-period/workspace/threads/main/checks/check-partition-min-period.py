import math
from fractions import Fraction


def lcm_list(vals):
    out = 1
    for v in vals:
        out = math.lcm(out, v)
    return out


def lagrange_coeffs(xs, ys):
    # Exact polynomial coefficients in x^0, ..., x^{d} interpolating (xs, ys)
    d = len(xs)
    poly = [Fraction(0)] * d
    for i in range(d):
        num = [Fraction(1)]
        den = Fraction(1)
        for j in range(d):
            if i == j:
                continue
            den *= Fraction(xs[i] - xs[j])
            nxt = [Fraction(0)] * (len(num) + 1)
            for k, c in enumerate(num):
                nxt[k] -= c * xs[j]
                nxt[k + 1] += c
            num = nxt
        scale = Fraction(ys[i]) / den
        for k in range(d):
            poly[k] += num[k] * scale
    return poly


def min_period(seq):
    L = len(seq)
    for d in range(1, L + 1):
        if L % d == 0 and all(seq[i] == seq[i % d] for i in range(L)):
            return d
    return L


def verify_tuple(a):
    n = len(a)
    L = lcm_list(a)
    max_k = n * L
    dp = [0] * (max_k + 1)
    dp[0] = 1
    for ai in a:
        for k in range(ai, max_k + 1):
            dp[k] += dp[k - ai]
    # For each residue r mod L, interpolate polynomial in k = r + t*L for t = 0..n-1
    coeff_tables = [[None] * L for _ in range(n)]
    for r in range(L):
        xs = [r + t * L for t in range(n)]
        ys = [dp[x] for x in xs]
        poly = lagrange_coeffs(xs, ys)
        for j in range(n):
            coeff_tables[j][r] = poly[j]
    for j in range(n):
        ms = [m for m in range(1, max(a) + 1) if sum(1 for ai in a if ai % m == 0) > j]
        expected = lcm_list(ms)
        got = min_period(coeff_tables[j])
        assert got == expected, f"a={a} j={j}: got {got}, expected {expected}"


# Test pairwise coprime tuples and tuples with max_{m>1} b_m <= 2
for a in [
    (1, 2, 3),
    (2, 3, 5),
    (1, 3, 4, 5),
    (1, 2, 2, 3),
    (1, 2, 2, 5),
    (2, 2, 3, 3),
    (1, 2, 4, 5),
    (1, 3, 3, 4),
]:
    verify_tuple(a)

print("PASS: all pairwise-coprime and max-multiplicity <= 2 partition period tests passed.")
