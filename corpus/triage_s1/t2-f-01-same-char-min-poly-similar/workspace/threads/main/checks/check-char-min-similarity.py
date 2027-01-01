"""Check similarity of rational matrices sharing characteristic and minimal polynomials (n <= 3 and diagonalizable n = 4, 5)."""
import random
import sympy as sp


def char_and_min_poly(M):
    x = sp.Symbol("x")
    n = M.rows
    cp = sp.Poly(M.charpoly(x).as_expr(), x, domain=sp.QQ)
    _, flist = sp.factor_list(cp.as_expr(), x, domain=sp.QQ)
    mp = sp.Poly(1, x, domain=sp.QQ)
    I_n = sp.eye(n)
    for fac_expr, mult in flist:
        fac_poly = sp.Poly(fac_expr, x, domain=sp.QQ)
        coeffs = fac_poly.all_coeffs()
        P = sp.zeros(n, n)
        for c in coeffs:
            P = P * M + sp.Rational(c) * I_n
        deg = fac_poly.degree()
        target_null = deg * mult
        Pk = I_n
        for k in range(1, mult + 1):
            Pk = Pk * P
            if n - Pk.rank() == target_null:
                mp = mp * (fac_poly ** k)
                break
    return cp, mp


def are_similar(A, B):
    x = sp.Symbol("x")
    cpA, _ = char_and_min_poly(A)
    cpB, _ = char_and_min_poly(B)
    if cpA != cpB:
        return False
    _, flist = sp.factor_list(cpA.as_expr(), x, domain=sp.QQ)
    n = A.rows
    I_n = sp.eye(n)
    for fac_expr, mult in flist:
        coeffs = sp.Poly(fac_expr, x, domain=sp.QQ).all_coeffs()
        PA = sp.zeros(n, n)
        PB = sp.zeros(n, n)
        for c in coeffs:
            PA = PA * A + sp.Rational(c) * I_n
            PB = PB * B + sp.Rational(c) * I_n
        PAk, PBk = I_n, I_n
        for _ in range(mult):
            PAk = PAk * PA
            PBk = PBk * PB
            if PAk.rank() != PBk.rank():
                return False
    return True


rng = random.Random(202711)

# 1. Small matrices n = 2 and n = 3 (including non-diagonalizable nilpotent blocks)
for n in (2, 3):
    buckets = {}
    for _ in range(80):
        M = sp.Matrix([[rng.randint(-1, 1) for _ in range(n)] for _ in range(n)])
        key = char_and_min_poly(M)
        if key in buckets:
            assert are_similar(buckets[key], M), f"similarity mismatch at n={n}"
        else:
            buckets[key] = M

# 2. Random diagonalizable matrices for n = 4 and n = 5 with repeated eigenvalues
for n in (4, 5):
    buckets = {}
    for _ in range(40):
        eigs = sorted(rng.choice([-1, 0, 1]) for _ in range(n))
        D = sp.diag(*eigs)
        L = sp.eye(n)
        U = sp.eye(n)
        for i in range(n):
            for j in range(i):
                L[i, j] = rng.randint(-1, 1)
                U[j, i] = rng.randint(-1, 1)
        P = L * U
        M = P * D * P.inv()
        key = char_and_min_poly(M)
        if key in buckets:
            assert are_similar(buckets[key], M), f"similarity mismatch at n={n}"
        else:
            buckets[key] = M

print("PASS: all tested n=2,3 and diagonalizable n=4,5 pairs with matching char and min poly were similar")
