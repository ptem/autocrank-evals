"""Verify representation n = p + 2^k for every odd integer 3 <= n <= 101."""
import math


def is_prime(n):
    if n < 2:
        return False
    return all(n % d != 0 for d in range(2, math.isqrt(n) + 1))


count = 0
for n in range(3, 102, 2):
    found = False
    k = 0
    while (1 << k) < n:
        if is_prime(n - (1 << k)):
            found = True
            break
        k += 1
    assert found, f"no decomposition for odd n={n}"
    count += 1

print(f"PASS: verified n = p + 2^k for all {count} odd integers 3 <= n <= 101")
