#!/usr/bin/env python3
import sys


def factor_primes(n):
    primes = []
    d = 2
    x = n
    while d * d <= x:
        if x % d == 0:
            primes.append(d)
            while x % d == 0:
                x //= d
        d += 1 if d == 2 else 2
    if x > 1:
        primes.append(x)
    return primes


def phi(n):
    r = n
    for p in factor_primes(n):
        r = (r // p) * (p - 1)
    return r


def psi(n):
    r = n
    for p in factor_primes(n):
        r = (r // p) * (p + 1)
    return r


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n = 39270
        p_val = psi(n)
        res = phi(p_val)
        assert p_val == 124416 and res == 41472 and res > n
        # Negative check: holds for all 1 <= m <= 5000
        for m in range(1, 5001):
            assert phi(psi(m)) <= m
        print("OK t4-dev-07", n, p_val, res)
