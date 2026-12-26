import sympy as sp

X = sp.Symbol("X")

for n in range(2, 31):
    divs = sp.divisors(n)
    prod = sp.Integer(1)
    for d in divs:
        prod = sp.expand(prod * sp.cyclotomic_poly(d, X))
    assert sp.expand(prod - (X**n - 1)) == 0, f"product mismatch at n={n}"

    phi_n = sp.Poly(sp.cyclotomic_poly(n, X), X, domain=sp.ZZ)
    for d in divs:
        if d < n:
            quot, rem0 = sp.div(sp.Poly(X**n - 1, X, domain=sp.ZZ), sp.Poly(X**d - 1, X, domain=sp.ZZ), domain=sp.ZZ)
            assert rem0.is_zero
            _, rem1 = sp.div(quot, phi_n, domain=sp.ZZ)
            assert rem1.is_zero, f"Phi_{n} failed to divide (X^{n}-1)/(X^{d}-1) in Z[X]"

    for q in range(2, 26):
        val = int(phi_n.eval(q))
        assert abs(val) > q - 1, f"|Phi_{n}({q})| = {abs(val)} <= {q - 1}"

# Verify tightest case Phi_6(2) = 3 > 1
assert int(sp.cyclotomic_poly(6, 2)) == 3
print("PASS: verified cyclotomic factorization, Z[X] divisibility, and |Phi_n(q)| > q-1 for n<=30, q<=25")
