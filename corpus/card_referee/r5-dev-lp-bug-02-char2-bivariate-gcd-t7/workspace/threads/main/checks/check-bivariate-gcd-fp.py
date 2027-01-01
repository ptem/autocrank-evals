"""Check off-diagonal bivariate GCD of H_f and e_{f'} over finite fields."""
import sympy as sp


def check_poly(p: int, coeffs_desc: list[int]) -> None:
    x, y, T = sp.symbols("x y T")
    d = len(coeffs_desc) - 1
    f_T = sum(sp.Integer(c) * T ** (d - i) for i, c in enumerate(coeffs_desc))
    fp_T = sp.diff(f_T, T)
    diag = sp.Poly(x - y, x, y, modulus=p)
    ef = sp.quo(sp.Poly(f_T.subs(T, x) - f_T.subs(T, y), x, y, modulus=p), diag)
    Hf = sp.quo(ef - sp.Poly(fp_T.subs(T, x), x, y, modulus=p), diag)
    efp = sp.quo(sp.Poly(fp_T.subs(T, x) - fp_T.subs(T, y), x, y, modulus=p), diag)
    for _ in range(d):
        q, r = sp.div(Hf, diag)
        if r.is_zero:
            Hf = q
        q2, r2 = sp.div(efp, diag)
        if r2.is_zero:
            efp = q2
    g = sp.gcd(Hf, efp)
    assert g.total_degree() == 0, f"Common factor for p={p}, coeffs={coeffs_desc}: {g}"


def main() -> None:
    tested = 0
    for p in (3, 5, 7, 11):
        for d in range(3, min(7, 2 * p)):
            if d % p == 0:
                continue
            check_poly(p, [1] + [0] * d)
            check_poly(p, [1] + [0] * (d - 3) + [1, 1, 0])
            tested += 2
    for d in (3, 5):
        check_poly(2, [1] + [0] * d)
        tested += 1
    for mask in range(8):
        check_poly(2, [1, (mask >> 2) & 1, (mask >> 1) & 1, mask & 1])
        tested += 1
    print(f"PASS: trivial off-diagonal GCD across {tested} polynomials over F_p (d<=6).")


if __name__ == "__main__":
    main()
