"""Verify (n - 1)! == -1 (mod n) iff n is prime for all integers 2 <= n <= 400."""
import math


def is_prime(n):
    if n < 2:
        return False
    return all(n % d != 0 for d in range(2, math.isqrt(n) + 1))


fact = 1
for n in range(2, 401):
    # fact holds (n - 1)!
    lhs = fact % n
    if is_prime(n):
        assert lhs == n - 1, f"prime n={n} failed congruence"
    else:
        assert lhs != n - 1, f"composite n={n} satisfied congruence"
    fact *= n

print("PASS: verified factorial primality congruence for all integers 2 <= n <= 400")
