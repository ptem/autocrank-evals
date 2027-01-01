#!/usr/bin/env python3
import math
import sys
import sympy as sp


def is_signed_perfect_small(n):
    divs = sp.divisors(n)[:-1]
    total = sum(divs)
    if total < n or (total - n) % 2 != 0:
        return False
    target = (total - n) // 2
    # Bitset subset sum for target
    bits = 1
    mask = (1 << (target + 1)) - 1
    for d in divs:
        bits = (bits | (bits << d)) & mask
    return bool((bits >> target) & 1)


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        a = 11025  # 3^2 * 5^2 * 7^2
        p = 22973
        n = a * p
        assert n % 2 == 1
        assert math.isqrt(n) ** 2 != n
        assert sp.isprime(p)
        assert a % p != 0
        sig_a = int(sp.divisor_sigma(a))
        sig_n = sig_a * (p + 1)
        assert sig_a == 22971 and p > sig_a
        assert sig_n >= 2 * n
        # Parity + modulus proof verification:
        # Proper divisors of n = a*p split into {d : d|a} and {p*d : d|a, d<a}.
        # Reducing sum_{d|a} eps_d d + p * sum_{d|a, d<a} eps'_{d} d = a*p mod p gives sum_{d|a} eps_d d == 0 (mod p).
        # Since |sum_{d|a} eps_d d| <= sigma(a) = 22971 < 22973 = p, this forces sum_{d|a} eps_d d = 0.
        # Yet all tau(a) = 27 divisors of a are odd, so any {-1, +1} sum of them is odd (never 0)!
        divs_a = sp.divisors(a)
        assert len(divs_a) == 27 and all(d % 2 == 1 for d in divs_a)
        # Negative check: smallest odd abundant nonsquare 945 and 1575 ARE signed-perfect
        assert is_signed_perfect_small(945)
        assert is_signed_perfect_small(1575)
        print("OK t4-f-14", n, sig_n, 2 * n)
