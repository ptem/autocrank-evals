#!/usr/bin/env python3
"""Falsification search for p | deg(P) whenever Phi_P(1) == 1 (mod P^2) in F_p[T]."""
from itertools import product
from sympy.polys.domains import ZZ
from sympy.polys.galoistools import gf_add, gf_irreducible_p, gf_mul, gf_pow_mod, gf_rem


def phi_P_of_1_mod_P2(P_desc, p):
    # P_desc is descending-degree coefficient list in Z/pZ
    P2 = gf_mul(P_desc, P_desc, p, ZZ)
    d = len(P_desc) - 1
    cur = [ZZ(1)]
    acc = [ZZ(P_desc[-1] % p)] if P_desc[-1] % p else []
    for k in range(1, d + 1):
        # Phi_T(cur) = T * cur + cur^p mod P^2
        t_cur = gf_rem(cur + [ZZ(0)], P2, p, ZZ) if cur else []
        cur_p = gf_pow_mod(cur, p, P2, p, ZZ) if cur else []
        cur = gf_add(t_cur, cur_p, p, ZZ)
        ck = P_desc[d - k] % p
        if ck and cur:
            scaled = [ZZ((int(ck) * int(c)) % p) for c in cur]
            acc = gf_add(acc, scaled, p, ZZ)
    return gf_rem(acc, P2, p, ZZ)


def run_checks():
    # Exhaustive check for all monic irreducibles of degree d <= 6 over F_3, d <= 5 over F_5, and d <= 3 over F_7
    checked = 0
    hits = 0
    for p, max_d in [(3, 6), (5, 5), (7, 3)]:
        for d in range(1, max_d + 1):
            for tail in product(range(p), repeat=d):
                P = [ZZ(1)] + [ZZ(c) for c in tail]
                if not gf_irreducible_p(P, p, ZZ):
                    continue
                checked += 1
                if phi_P_of_1_mod_P2(P, p) == [ZZ(1)]:
                    hits += 1
                    assert d % p == 0, f"counterexample p={p}, P={P}"
    assert checked > 1000 and hits >= 2


if __name__ == "__main__":
    run_checks()
    print("PASS: all tested odd-characteristic irreducibles over F_3, F_5, F_7 satisfied p | deg(P) whenever Phi_P(1) == 1 (mod P^2)")
