"""Search for integer solutions to x^2 - d y^2 = -1 across small admissible d and primes p = 1 (mod 4)."""
import math


def is_prime(n):
    if n < 2:
        return False
    for p in range(2, math.isqrt(n) + 1):
        if n % p == 0:
            return False
    return True


def is_squarefree_no_3mod4(d):
    n = d
    p = 2
    while p * p <= n:
        if n % p == 0:
            n //= p
            if n % p == 0:
                return False
            if p % 4 == 3:
                return False
        p += 1
    if n > 1 and n % 4 == 3:
        return False
    return True


def cf_period_sqrt(d):
    a0 = math.isqrt(d)
    assert a0 * a0 != d
    m, q, a = 0, 1, a0
    period = 0
    while True:
        m = q * a - m
        q = (d - m * m) // q
        a = (a0 + m) // q
        period += 1
        if a == 2 * a0:
            return period


# 1. All admissible squarefree integers 2 <= d <= 30
tested_small = 0
for d in range(2, 31):
    if is_squarefree_no_3mod4(d):
        assert cf_period_sqrt(d) % 2 == 1, f"no negative unit for d={d}"
        tested_small += 1

# 2. All primes p = 1 (mod 4) up to 400
tested_primes = 0
for p in range(5, 401, 4):
    if is_prime(p):
        assert cf_period_sqrt(p) % 2 == 1, f"no negative unit for prime p={p}"
        tested_primes += 1

print(f"PASS: verified {tested_small} admissible d <= 30 and {tested_primes} primes p = 1 (mod 4) <= 400")
