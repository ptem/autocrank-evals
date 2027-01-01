#!/usr/bin/env python3
"""Falsification search for phi(psi(n)) <= n across small, prime-power, and smooth integers."""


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
    res = n
    for p in factor_primes(n):
        res = (res // p) * (p - 1)
    return res


def psi(n):
    res = n
    for p in factor_primes(n):
        res = (res // p) * (p + 1)
    return res


def run_checks():
    # Exhaustive check up to 20000
    for n in range(1, 20001):
        assert phi(psi(n)) <= n, f"failed at {n}"

    # All primes up to 50000 and prime powers up to 10^6
    sieve = bytearray(b"\x01") * 50001
    sieve[0] = sieve[1] = 0
    for i in range(2, 224):
        if sieve[i]:
            sieve[i * i : 50001 : i] = b"\x00" * len(sieve[i * i : 50001 : i])
    for p in range(2, 50001):
        if sieve[p]:
            assert phi(psi(p)) <= p
            pk = p * p
            while pk <= 10**6:
                assert phi(psi(pk)) <= pk
                pk *= p

    # All 7-smooth numbers up to 10^7
    smooth = [1]
    for p in (2, 3, 5, 7):
        extra = []
        for x in smooth:
            v = x * p
            while v <= 10**7:
                extra.append(v)
                v *= p
        smooth.extend(extra)
    for n in smooth:
        assert phi(psi(n)) <= n


if __name__ == "__main__":
    run_checks()
    print("PASS: phi(psi(n)) <= n held for all n <= 20000, prime powers, and 7-smooth integers")
