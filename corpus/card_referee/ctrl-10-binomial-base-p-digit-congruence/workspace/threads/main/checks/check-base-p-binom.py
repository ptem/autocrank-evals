import math

def digit_prod(m, n, p):
    res = 1
    while m > 0 or n > 0:
        mi, ni = m % p, n % p
        res = (res * (math.comb(mi, ni) if ni <= mi else 0)) % p
        m //= p
        n //= p
    return res

for p in (2, 3, 5, 7, 11):
    for m in range(0, 40):
        for n in range(0, 45):
            lhs = (math.comb(m, n) if n <= m else 0) % p
            assert lhs == digit_prod(m, n, p)

print("PASS: verified base-p binomial congruence for p in {2,3,5,7,11} and 0<=m<40, 0<=n<45")
