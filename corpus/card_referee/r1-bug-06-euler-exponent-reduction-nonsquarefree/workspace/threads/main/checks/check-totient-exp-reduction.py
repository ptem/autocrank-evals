"""Check a^r == a^s (mod m) whenever r == s (mod phi(m)) across primes and distinct-prime semiprimes."""
import math


def is_prime(n):
    if n < 2:
        return False
    return all(n % p != 0 for p in range(2, math.isqrt(n) + 1))


def phi(m):
    return sum(1 for k in range(1, m + 1) if math.gcd(k, m) == 1)


primes = [p for p in range(2, 48) if is_prime(p)]
moduli = list(primes)
for i, p in enumerate(primes):
    for q in primes[i + 1 :]:
        if p * q <= 180:
            moduli.append(p * q)

tested = 0
for m in sorted(moduli):
    ph = phi(m)
    for a in range(m):
        for r in range(1, min(ph, 8) + 1):
            for k in (1, 2, 3):
                s = r + k * ph
                assert pow(a, r, m) == pow(a, s, m), f"failed for m={m}, a={a}, r={r}, s={s}"
                tested += 1

print(f"PASS: verified {tested} exponent-reduction congruences across {len(moduli)} prime and semiprime moduli")
