#!/usr/bin/env python3
import sys


# Arithmetic in F_{19^3} = F_{19}[c] / (c^3 - 8c^2 - 4c - 11)
P_CHAR = 19
MOD_C = [8, 15, 11, 1]  # c^3 + 11 c^2 + 15 c + 8 == c^3 - 8c^2 - 4c - 11 (mod 19)
Q = P_CHAR ** 3


def f_add(a, b):
    return ((a[0] + b[0]) % 19, (a[1] + b[1]) % 19, (a[2] + b[2]) % 19)


def f_sub(a, b):
    return ((a[0] - b[0]) % 19, (a[1] - b[1]) % 19, (a[2] - b[2]) % 19)


def f_mul(a, b):
    r = [0, 0, 0, 0, 0]
    for i in range(3):
        for j in range(3):
            r[i + j] = (r[i + j] + a[i] * b[j]) % 19
    # Reduce c^4 and c^3 using c^3 = 8c^2 + 4c + 11
    for deg in (4, 3):
        coef = r[deg]
        if coef:
            r[deg] = 0
            r[deg - 3] = (r[deg - 3] + coef * 11) % 19
            r[deg - 2] = (r[deg - 2] + coef * 4) % 19
            r[deg - 1] = (r[deg - 1] + coef * 8) % 19
    return (r[0], r[1], r[2])


def f_pow(a, e):
    res = (1, 0, 0)
    base = a
    while e > 0:
        if e & 1:
            res = f_mul(res, base)
        base = f_mul(base, base)
        e >>= 1
    return res


def f_inv(a):
    assert a != (0, 0, 0)
    return f_pow(a, Q - 2)


ZERO = (0, 0, 0)
ONE = (1, 0, 0)


def p_trim(a):
    a = list(a)
    while len(a) > 1 and a[-1] == ZERO:
        a.pop()
    return a


def p_add(a, b):
    n = max(len(a), len(b))
    return p_trim([f_add(a[i] if i < len(a) else ZERO, b[i] if i < len(b) else ZERO) for i in range(n)])


def p_sub(a, b):
    n = max(len(a), len(b))
    return p_trim([f_sub(a[i] if i < len(a) else ZERO, b[i] if i < len(b) else ZERO) for i in range(n)])


def p_mul(a, b):
    res = [ZERO] * (len(a) + len(b) - 1)
    for i, x in enumerate(a):
        if x != ZERO:
            for j, y in enumerate(b):
                if y != ZERO:
                    res[i + j] = f_add(res[i + j], f_mul(x, y))
    return p_trim(res)


def p_rem(a, mod):
    a = p_trim(a)
    dm = len(mod) - 1
    inv_l = f_inv(mod[-1])
    while len(a) - 1 >= dm and not (len(a) == 1 and a[0] == ZERO):
        shift = len(a) - 1 - dm
        coef = f_mul(a[-1], inv_l)
        for i in range(dm + 1):
            a[shift + i] = f_sub(a[shift + i], f_mul(coef, mod[i]))
        a = p_trim(a)
    return a


def p_pow_mod(a, e, mod):
    res = [ONE]
    base = p_rem(a, mod)
    while e > 0:
        if e & 1:
            res = p_rem(p_mul(res, base), mod)
        base = p_rem(p_mul(base, base), mod)
        e >>= 1
    return res


def p_gcd(a, b):
    a, b = p_trim(a), p_trim(b)
    while not (len(b) == 1 and b[0] == ZERO):
        a, b = b, p_rem(a, b)
    return a


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        # 1. Verify c^3 - 8c^2 - 4c - 11 is irreducible over F_19 (degree 3: no root in F_19)
        for x in range(19):
            assert (x**3 - 8 * x**2 - 4 * x - 11) % 19 != 0
        # 2. Construct monic degree-5 P(T) over F_{19^3}
        P = [
            (6, 17, 5),
            (3, 3, 11),
            (2, 5, 6),
            (3, 7, 18),
            (11, 17, 9),
            ONE,
        ]
        # Verify irreducibility of P over F_q: gcd(T^{q^k} - T, P) == 1 for k = 1, 2
        T = [ZERO, ONE]
        Tq = p_pow_mod(T, Q, P)
        assert len(p_gcd(p_sub(Tq, T), P)) == 1
        Tq2 = p_pow_mod(Tq, Q, P)
        assert len(p_gcd(p_sub(Tq2, T), P)) == 1
        # Verify Phi_P(1) == 1 (mod P^2)
        P2 = p_mul(P, P)
        cur = [ONE]
        acc = [P[0]]
        for k in range(1, len(P)):
            t_cur = p_rem([ZERO] + cur, P2)
            cur_q = p_pow_mod(cur, Q, P2)
            cur = p_add(t_cur, cur_q)
            acc = p_add(acc, p_rem([f_mul(P[k], c) for c in cur], P2))
        assert acc == [ONE]
        assert 5 % 19 != 0
        # Negative check: modifying constant term by +1 breaks Phi_P(1) == 1 (mod P^2)
        P_alt = list(P)
        P_alt[0] = f_add(P_alt[0], ONE)
        P_alt2 = p_mul(P_alt, P_alt)
        cur = [ONE]
        acc_alt = [P_alt[0]]
        for k in range(1, len(P_alt)):
            cur = p_add(p_rem([ZERO] + cur, P_alt2), p_pow_mod(cur, Q, P_alt2))
            acc_alt = p_add(acc_alt, p_rem([f_mul(P_alt[k], c) for c in cur], P_alt2))
        assert acc_alt != [ONE]
        print("OK t4-f-17 deg=5 over F_{19^3}")
