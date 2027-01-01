"""Check similarity of rational matrices sharing characteristic and minimal polynomials (d <= 3 and diagonalizable d = 4, 5)."""
import random
import sympy as sp


def char_and_min_poly(mat):
    lam = sp.Symbol("lam")
    d = mat.rows
    cp = sp.Poly(mat.charpoly(lam).as_expr(), lam, domain=sp.QQ)
    _, flist = sp.factor_list(cp.as_expr(), lam, domain=sp.QQ)
    mp = sp.Poly(1, lam, domain=sp.QQ)
    I_d = sp.eye(d)
    for fac_expr, mult in flist:
        fac_poly = sp.Poly(fac_expr, lam, domain=sp.QQ)
        coeffs = fac_poly.all_coeffs()
        F = sp.zeros(d, d)
        for c in coeffs:
            F = F * mat + sp.Rational(c) * I_d
        deg = fac_poly.degree()
        target_null = deg * mult
        Fk = I_d
        for k in range(1, mult + 1):
            Fk = Fk * F
            if d - Fk.rank() == target_null:
                mp = mp * (fac_poly ** k)
                break
    return cp, mp


def are_similar(M, N):
    lam = sp.Symbol("lam")
    cpM, _ = char_and_min_poly(M)
    cpN, _ = char_and_min_poly(N)
    if cpM != cpN:
        return False
    _, flist = sp.factor_list(cpM.as_expr(), lam, domain=sp.QQ)
    d = M.rows
    I_d = sp.eye(d)
    for fac_expr, mult in flist:
        coeffs = sp.Poly(fac_expr, lam, domain=sp.QQ).all_coeffs()
        FM = sp.zeros(d, d)
        FN = sp.zeros(d, d)
        for c in coeffs:
            FM = FM * M + sp.Rational(c) * I_d
            FN = FN * N + sp.Rational(c) * I_d
        FMk, FNk = I_d, I_d
        for _ in range(mult):
            FMk = FMk * FM
            FNk = FNk * FN
            if FMk.rank() != FNk.rank():
                return False
    return True


rng = random.Random(202711)

# 1. Small matrices d = 2 and d = 3 (including non-diagonalizable nilpotent blocks)
for d in (2, 3):
    buckets = {}
    for _ in range(80):
        M = sp.Matrix([[rng.randint(-1, 1) for _ in range(d)] for _ in range(d)])
        key = char_and_min_poly(M)
        if key in buckets:
            assert are_similar(buckets[key], M), f"similarity mismatch at d={d}"
        else:
            buckets[key] = M

# 2. Random diagonalizable matrices for d = 4 and d = 5 with repeated eigenvalues
for d in (4, 5):
    buckets = {}
    for _ in range(40):
        eigs = sorted(rng.choice([-1, 0, 1]) for _ in range(d))
        D = sp.diag(*eigs)
        L = sp.eye(d)
        U = sp.eye(d)
        for i in range(d):
            for j in range(i):
                L[i, j] = rng.randint(-1, 1)
                U[j, i] = rng.randint(-1, 1)
        S = L * U
        M = S * D * S.inv()
        key = char_and_min_poly(M)
        if key in buckets:
            assert are_similar(buckets[key], M), f"similarity mismatch at d={d}"
        else:
            buckets[key] = M

print("PASS: all tested d=2,3 and diagonalizable d=4,5 pairs with matching char and min poly were similar")
