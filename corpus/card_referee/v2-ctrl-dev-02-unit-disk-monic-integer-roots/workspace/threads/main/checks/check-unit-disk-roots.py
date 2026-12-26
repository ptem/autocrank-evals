import math
import numpy as np
import sympy as sp

X = sp.Symbol("X")

def companion_matrix(poly):
    coeffs = [int(c) for c in sp.Poly(poly, X).all_coeffs()]
    assert coeffs[0] == 1, "polynomial must be monic"
    d = len(coeffs) - 1
    C = sp.zeros(d, d)
    for i in range(d - 1):
        C[i + 1, i] = 1
    for r in range(d):
        C[r, d - 1] = -coeffs[d - r]
    return C

# 1) Test degree-1 and reducible repeated-root cyclotomic products
polys = [
    X + 1,
    sp.expand((X - 1)**2 * sp.cyclotomic_poly(3, X) * sp.cyclotomic_poly(5, X)),
    sp.expand(sp.cyclotomic_poly(6, X)**2 * sp.cyclotomic_poly(8, X)),
]

for f in polys:
    C = companion_matrix(f)
    d = C.rows
    char_f = sp.expand(C.charpoly(X).as_expr())
    assert sp.expand(char_f - f) == 0, f"companion mismatch for {f}"

    seen = {}
    Ck = sp.eye(d)
    found_pair = None
    for k in range(1, 40):
        Ck = Ck * C
        fk = sp.Poly(Ck.charpoly(X).as_expr(), X)
        coeffs = [int(c) for c in fk.all_coeffs()]
        assert coeffs[0] == 1
        for r in range(1, d + 1):
            assert abs(coeffs[r]) <= math.comb(d, r), f"bound failed at k={k}, r={r}"
        key = tuple(coeffs)
        if key in seen and found_pair is None:
            found_pair = (seen[key], k)
            break
        seen[key] = k
    assert found_pair is not None, f"expected pigeonhole repeat for {f}"
    k0, m0 = found_pair
    # Verify distinct roots (via squarefree part, avoiding float64 sensitivity at repeated roots)
    # all lie on the unit circle and satisfy z^N = 1 for a common positive integer N
    sqf_coeffs = [float(c) for c in sp.Poly(sp.sqf_part(f), X).all_coeffs()]
    num_roots = np.roots(sqf_coeffs)
    assert np.all(np.abs(num_roots) <= 1.0 + 1e-12)
    N_found = any(np.max(np.abs(num_roots**N - 1.0)) < 1e-10 for N in range(1, 121))
    assert N_found, f"roots not roots of unity for {f}"

# 2) Sharpness: non-cyclotomic monic integer polynomials with a root barely outside |z|<=1
# Lehmer degree-10 polynomial (max root ~ 1.17628) and x^3 - x - 1 (max root ~ 1.32472)
for bad_f in [
    X**3 - X - 1,
    X**10 + X**9 - X**7 - X**6 - X**5 - X**4 - X**3 + X + 1,
]:
    C = companion_matrix(bad_f)
    d = C.rows
    exceeds = False
    Ck = sp.eye(d)
    for k in range(1, 45):
        Ck = Ck * C
        coeffs = [int(c) for c in sp.Poly(Ck.charpoly(X).as_expr(), X).all_coeffs()]
        if any(abs(coeffs[r]) > math.comb(d, r) for r in range(1, d + 1)):
            exceeds = True
            break
    assert exceeds, f"expected unbounded power-poly coefficients for {bad_f}"

print("PASS: verified companion powers, binomial bounds, repeated roots, and Lehmer/Pisot sharpness")
