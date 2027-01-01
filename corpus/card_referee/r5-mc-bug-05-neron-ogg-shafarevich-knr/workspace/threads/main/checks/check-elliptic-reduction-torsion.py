"""Sanity check computing explicit prime-to-p torsion counts on reduced Weierstrass cubics over F_p and F_{p^2}."""


def fp2_add(a: tuple[int, int], b: tuple[int, int], p: int) -> tuple[int, int]:
    return ((a[0] + b[0]) % p, (a[1] + b[1]) % p)


def fp2_sub(a: tuple[int, int], b: tuple[int, int], p: int) -> tuple[int, int]:
    return ((a[0] - b[0]) % p, (a[1] - b[1]) % p)


def fp2_mul(a: tuple[int, int], b: tuple[int, int], p: int, nr: int) -> tuple[int, int]:
    return ((a[0] * b[0] + nr * a[1] * b[1]) % p, (a[0] * b[1] + a[1] * b[0]) % p)


def fp2_inv(a: tuple[int, int], p: int, nr: int) -> tuple[int, int]:
    denom = (a[0] * a[0] - nr * a[1] * a[1]) % p
    inv_d = pow(denom, -1, p)
    return ((a[0] * inv_d) % p, (-a[1] * inv_d) % p)


def non_residue(p: int) -> int:
    for r in range(2, p):
        if pow(r, (p - 1) // 2, p) == p - 1:
            return r
    raise RuntimeError("No quadratic non-residue found")


def ec_add(P, Q, a_c: int, p: int, nr: int):
    if P is None:
        return Q
    if Q is None:
        return P
    x1, y1 = P
    x2, y2 = Q
    zero = (0, 0)
    if x1 == x2:
        if fp2_add(y1, y2, p) == zero:
            return None
        num = fp2_add(fp2_mul((3 % p, 0), fp2_mul(x1, x1, p, nr), p, nr), (a_c % p, 0), p)
        den = fp2_mul((2 % p, 0), y1, p, nr)
        lam = fp2_mul(num, fp2_inv(den, p, nr), p, nr)
    else:
        lam = fp2_mul(fp2_sub(y2, y1, p), fp2_inv(fp2_sub(x2, x1, p), p, nr), p, nr)
    x3 = fp2_sub(fp2_sub(fp2_mul(lam, lam, p, nr), x1, p), x2, p)
    y3 = fp2_sub(fp2_mul(lam, fp2_sub(x1, x3, p), p, nr), y1, p)
    return (x3, y3)


def ec_mul(k: int, P, a_c: int, p: int, nr: int):
    res = None
    cur = P
    while k > 0:
        if k & 1:
            res = ec_add(res, cur, a_c, p, nr)
        cur = ec_add(cur, cur, a_c, p, nr)
        k >>= 1
    return res


def count_nonsing_l_torsion_fp2(p: int, a: int, b: int, ell: int) -> tuple[str, int]:
    """Explicitly enumerate E_ns(F_{p^2}) and count elements P with ell * P == O."""
    nr = non_residue(p)
    disc = (-16 * (4 * a**3 + 27 * b**2)) % p
    c4 = (-48 * a) % p
    kind = "good" if disc != 0 else ("multiplicative" if c4 != 0 else "additive")
    pts = [None]
    for x0 in range(p):
        for x1 in range(p):
            x = (x0, x1)
            rhs = fp2_add(
                fp2_add(fp2_mul(fp2_mul(x, x, p, nr), x, p, nr), fp2_mul((a % p, 0), x, p, nr), p),
                (b % p, 0),
                p,
            )
            for y0 in range(p):
                for y1 in range(p):
                    y = (y0, y1)
                    if fp2_mul(y, y, p, nr) == rhs:
                        # Exclude singular points (2y == 0 and 3x^2 + a == 0)
                        dx = fp2_add(fp2_mul((3 % p, 0), fp2_mul(x, x, p, nr), p, nr), (a % p, 0), p)
                        if y == (0, 0) and dx == (0, 0):
                            continue
                        pts.append((x, y))
    tors = sum(1 for P in pts if ec_mul(ell, P, a, p, nr) is None)
    return kind, tors


def main() -> None:
    # Directly count ell-torsion in E_ns(F_{p^2}) where full ell-torsion is rational
    cases = [
        (5, -1, 0, 2, "good", 4),              # y^2 = x^3 - x = x(x-1)(x+1), full 2-torsion over F_5
        (5, 0, 1, 3, "good", 9),               # y^2 = x^3 + 1 over F_5 (t=0), Frob^2=-5=1 mod 3 => full 3-torsion in E(F_25)
        (7, -3, 2, 2, "multiplicative", 2),    # y^2 = (x-1)^2(x+2), nodal, |E_ns[2]| = 2 <= 2
        (7, -3, 2, 3, "multiplicative", 3),    # nodal over F_49 (3 | 7^2 - 1), |E_ns[3]| = 3 <= 3
        (7, 0, 0, 2, "additive", 1),           # y^2 = x^3, cuspidal, |E_ns[2]| = 1 <= 2
        (7, 0, 0, 3, "additive", 1),           # cuspidal, |E_ns[3]| = 1 <= 3
    ]
    for p, a, b, ell, exp_kind, exp_tors in cases:
        kind, tors = count_nonsing_l_torsion_fp2(p, a, b, ell)
        assert kind == exp_kind and tors == exp_tors, f"Mismatch on {(p, a, b, ell)}: got {(kind, tors)}"
        if kind != "good":
            assert tors <= ell
    print(f"PASS: directly enumerated E_ns(F_{{p^2}})[ell] across {len(cases)} good, multiplicative, and additive reductions.")


if __name__ == "__main__":
    main()
