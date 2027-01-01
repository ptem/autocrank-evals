"""Verify integrality of (2m)! (2n)! / (m! n! (m + n)!) across 0 <= m, n <= 60 and large prime-aligned pairs."""
import math


def v_p_fact(k, p):
    total = 0
    cur = p
    while cur <= k:
        total += k // cur
        cur *= p
    return total


facts = [math.factorial(k) for k in range(121)]
for m in range(61):
    for n in range(61):
        num = facts[2 * m] * facts[2 * n]
        den = facts[m] * facts[n] * facts[m + n]
        assert num % den == 0, f"non-integer at (m, n) = ({m}, {n})"

primes = [p for p in range(2, 500) if all(p % d != 0 for d in range(2, math.isqrt(p) + 1))]
large_pairs = [(p // 2, p - p // 2) for p in primes if p > 100] + [(p // 3, p - p // 3) for p in primes if p > 100]
for m, n in large_pairs:
    for p in primes:
        if p > max(2 * m, 2 * n):
            break
        vp = v_p_fact(2 * m, p) + v_p_fact(2 * n, p) - v_p_fact(m, p) - v_p_fact(n, p) - v_p_fact(m + n, p)
        assert vp >= 0, f"negative p-adic valuation at ({m}, {n}), p={p}"

print(f"PASS: verified integrality on all 3721 pairs 0 <= m,n <= 60 and {len(large_pairs)} large prime-aligned pairs")
