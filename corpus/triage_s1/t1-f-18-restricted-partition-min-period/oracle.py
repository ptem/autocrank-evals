#!/usr/bin/env python3
"""Oracle for t1-f-18-restricted-partition-min-period."""
import math
import sys
from fractions import Fraction


def lcm_list(vals):
    out = 1
    for v in vals:
        out = math.lcm(out, v)
    return out


def lagrange_coeffs(xs, ys):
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


def check_witness(a):
    if not a or any(x < 1 for x in a):
        return False
    n = len(a)
    L = lcm_list(a)
    max_k = n * L
    dp = [0] * (max_k + 1)
    dp[0] = 1
    for ai in a:
        for k in range(ai, max_k + 1):
            dp[k] += dp[k - ai]
    coeff_tables = [[None] * L for _ in range(n)]
    for r in range(L):
        xs = [r + t * L for t in range(n)]
        ys = [dp[x] for x in xs]
        poly = lagrange_coeffs(xs, ys)
        for j in range(n):
            coeff_tables[j][r] = poly[j]
    for j in range(n):
        ms = [m for m in range(1, max(a) + 1) if sum(1 for ai in a if ai % m == 0) > j]
        if min_period(coeff_tables[j]) != lcm_list(ms):
            return True
    return False


def discover_counterexample():
    # Fast truncated-series check for exact z = -1 constant-term cancellation in tuples (1, 1, 2, 2, 2, 2, odd)
    # Using Taylor series of F(t) = 1 / ((1 - e^{-2t})^4 (1 + e^{-t})^2 (1 + e^{-m t})) at t=0 -> coeff of t^0 = 0
    # Equivalently coeff of t^4 in (t / (1 - e^{-2t}))^4 / ((1 + e^{-t})^2 (1 + e^{-m t})) == 0
    def poly_mul(p, q, deg):
        out = [Fraction(0)] * (deg + 1)
        for i in range(deg + 1):
            for j in range(deg + 1 - i):
                out[i + j] += p[i] * q[j]
        return out

    def poly_inv(p, deg):
        out = [Fraction(0)] * (deg + 1)
        out[0] = Fraction(1) / p[0]
        for k in range(1, deg + 1):
            s = sum(p[i] * out[k - i] for i in range(1, k + 1))
            out[k] = -s / p[0]
        return out

    def exp_neg(c, deg):
        # e^{-c t} up to t^deg
        out = [Fraction(1)]
        for k in range(1, deg + 1):
            out.append(out[-1] * Fraction(-c, k))
        return out

    deg = 4
    # (1 - e^{-2t}) / t = 2 - 2t + 4/3 t^2 - 2/3 t^3 + 4/15 t^4
    e2 = exp_neg(2, deg + 1)
    f_even = [-e2[k + 1] for k in range(deg + 1)]
    inv_even = poly_inv(f_even, deg)
    even4 = inv_even
    for _ in range(3):
        even4 = poly_mul(even4, inv_even, deg)
    e1 = exp_neg(1, deg)
    one_plus_e1 = [e1[k] + (1 if k == 0 else 0) for k in range(deg + 1)]
    inv_1 = poly_inv(one_plus_e1, deg)
    base = poly_mul(even4, poly_mul(inv_1, inv_1, deg), deg)
    for m in range(1, 30, 2):
        em = exp_neg(m, deg)
        one_plus_em = [em[k] + (1 if k == 0 else 0) for k in range(deg + 1)]
        tot = poly_mul(base, poly_inv(one_plus_em, deg), deg)
        if tot[3] == 0:
            cand = (1, 1, 2, 2, 2, 2, m)
            if check_witness(cand):
                return cand
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        a = discover_counterexample()
        assert check_witness(a)
        assert not check_witness((1, 2, 2, 3))
        print("OK t1-f-18", a)
