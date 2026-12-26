import itertools
import sympy as sp

x1, x2, x3, x4 = sp.symbols("x1 x2 x3 x4")
vars4 = (x1, x2, x3, x4)

def reduce_var(poly_expr, var, S_prime, dom):
    g = sp.Poly(sp.prod(var - s for s in S_prime), var, domain=dom)
    p = sp.Poly(poly_expr, *vars4, domain=dom)
    out = sp.Integer(0)
    for monom, coeff in p.terms():
        idx = vars4.index(var)
        m = monom[idx]
        other = sp.Integer(1)
        for j, exp in enumerate(monom):
            if j != idx and exp:
                other *= vars4[j] ** exp
        _, rem = sp.div(sp.Poly(var**m, var, domain=dom), g, domain=dom)
        out += coeff * other * rem.as_expr()
    return sp.Poly(out, *vars4, domain=dom)

# Test over GF(7), GF(11), and QQ with (t1, t2, t3, t4) = (2, 1, 1, 0), D = 4
f_expr = 2 * x1**2 * x2 * x3 + 3 * x1**4 - x2**4 + x1 * x2 * x4 + x3**2 * x4 + 1
ts = (2, 1, 1, 0)
S_primes = ([0, 2, 4], [1, 3], [0, 4], [2])

for dom in (sp.GF(7), sp.GF(11), sp.QQ):
    r = sp.Poly(f_expr, *vars4, domain=dom)
    orig_coeff = r.coeff_monomial(ts)
    assert orig_coeff != 0
    grid = list(itertools.product(*S_primes))
    orig_vals = {pt: r.eval(dict(zip(vars4, pt))) for pt in grid}

    for i, var in enumerate(vars4):
        r = reduce_var(r.as_expr(), var, S_primes[i], dom)
        # (I1) identical on grid
        for pt in grid:
            assert r.eval(dict(zip(vars4, pt))) == orig_vals[pt]
        # (I2) deg_{x_j} <= t_j for j <= i
        for j in range(i + 1):
            assert r.degree(vars4[j]) <= ts[j]
        # (I3) total degree <= D = 4
        assert r.total_degree() <= sum(ts)
        # (I4) leading target monomial coefficient preserved
        assert r.coeff_monomial(ts) == orig_coeff

    assert any(orig_vals[pt] != 0 for pt in grid), f"no nonvanishing grid point over {dom}"

# Sharpness test over GF(5): |S_1| = t_1 = 2 allows identical vanishing on grid
f_sharp = sp.expand((x1 - 1) * (x1 - 2) * (x2 - 3))
for s1, s2 in itertools.product([1, 2], [0, 3]):
    assert int(f_sharp.subs({x1: s1, x2: s2})) % 5 == 0

print("PASS: verified invariants (I1)-(I4) over GF(7), GF(11), QQ and grid-size sharpness")
