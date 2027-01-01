"""Sanity check: verify [n]_A = eta o eps on finite group dual Hopf algebras over Q and alpha_2 x alpha_2 over F_2."""
import sympy as sp


def check_group_dual_hopf(group_elems, mul_fn, inv_fn, identity):
    # A = Q^G with basis e_g (indicator of g); mu(e_g, e_h) = delta_{g,h} e_g
    # Delta(e_g) = sum_{xy=g} e_x (x) e_y, eps(e_g) = delta_{g, 1}
    # For any f, h : A -> A, (f * h)(e_g) = sum_{xy=g} f(e_x) * h(e_y)
    # In the indicator basis, f(e_g) = sum_u F[g, u] e_u, and pointwise product is entrywise!
    n = len(group_elems)
    idx = {g: i for i, g in enumerate(group_elems)}
    # Represent map f by dict g -> vector of length n
    def conv(f, h):
        out = {g: [0] * n for g in group_elems}
        for g in group_elems:
            for x in group_elems:
                y = mul_fn(inv_fn(x), g)
                fx = f[x]
                hy = h[y]
                for u in range(n):
                    out[g][u] += fx[u] * hy[u]
        return out

    id_map = {g: [1 if i == idx[g] else 0 for i in range(n)] for g in group_elems}
    eta_eps = {g: ([1] * n if g == identity else [0] * n) for g in group_elems}
    cur = eta_eps
    for _ in range(n):
        cur = conv(cur, id_map)
    assert cur == eta_eps, f"Failed [n] == eta o eps for group of order {n}"


def check_alpha2_sq_f2():
    # Rank-4 Hopf algebra A = F_2[U, V]/(U^2, V^2) with primitive U, V:
    # Delta(U) = U (x) 1 + 1 (x) U, Delta(V) = V (x) 1 + 1 (x) V, eps(U)=eps(V)=0
    # [k](U) = k U, [k](V) = k V -> [2](U) = 0, [2](V) = 0 -> [4] = eta o eps!
    u, v = sp.symbols("u v")
    def red(expr):
        p = sp.Poly(sp.expand(expr), u, v, modulus=2)
        res = 0
        for (du, dv), c in p.terms():
            if du < 2 and dv < 2 and (c % 2):
                res += u**du * v**dv
        return res
    # On algebra homs f, g: (f * g)(U) = f(U) + g(U), (f * g)(V) = f(V) + g(V)
    fU, fV = sp.Integer(0), sp.Integer(0)
    for _ in range(4):
        fU = red(fU + u)
        fV = red(fV + v)
    assert fU == 0 and fV == 0


def main():
    # C_4
    check_group_dual_hopf([0, 1, 2, 3], lambda a, b: (a + b) % 4, lambda a: (-a) % 4, 0)
    # V_4
    check_group_dual_hopf([(0, 0), (0, 1), (1, 0), (1, 1)],
                          lambda a, b: (a[0] ^ b[0], a[1] ^ b[1]), lambda a: a, (0, 0))
    # S_3 (non-abelian order 6!)
    s3 = [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)]
    def mul_s3(p, q): return tuple(p[q[i]] for i in range(3))
    def inv_s3(p):
        inv = [0] * 3
        for i, v in enumerate(p): inv[v] = i
        return tuple(inv)
    check_group_dual_hopf(s3, mul_s3, inv_s3, (0, 1, 2))
    check_alpha2_sq_f2()
    print("OK: [n]_A = eta o eps verified on C_4, V_4, S_3 over Q and alpha_2 x alpha_2 over F_2.")


if __name__ == "__main__":
    main()
