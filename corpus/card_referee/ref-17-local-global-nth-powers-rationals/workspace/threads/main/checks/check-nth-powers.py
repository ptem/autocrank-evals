import sympy

primes = list(sympy.primerange(3, 400))

def is_nth_power_int(a, n):
    if a < 0 and n % 2 == 0:
        return False
    r = round(abs(a) ** (1.0 / n))
    for cand in (r - 1, r, r + 1):
        if cand >= 0 and cand ** n == abs(a):
            return True
    return False

# Check n in {2, 3, 4, 5, 6, 7} across a in {-30..30} \ {0}
checked = 0
for n in range(2, 8):
    for a in range(-30, 31):
        if a == 0 or is_nth_power_int(a, n):
            continue
        # Expect a witness prime p > 5 where x^n = a (mod p) has no root
        witness = None
        for p in primes:
            if p <= 5 or a % p == 0:
                continue
            g = sympy.gcd(n, p - 1)
            if pow(a % p, (p - 1) // int(g), p) != 1:
                witness = p
                break
        assert witness is not None, f"counterexample candidate n={n}, a={a}"
        checked += 1

print(f"PASS: every non-n-th power for n=2..7, |a|<=30 had a prime obstruction ({checked} cases)")
