#!/usr/bin/env python3
import sys
import mpmath as mp
import sympy as sp


def root_params_mp(k):
    l = k // 2
    cs = []
    cbars = []
    for j in range(1, l + 1):
        u = mp.cos(j * mp.pi / (k + 1))
        r = mp.sqrt(1 + u * u)
        cs.append(u + r)
        cbars.append(u - r)
    vals = []
    for mask in range(1 << l):
        p = mp.mpf(1)
        for j in range(l):
            p *= cs[j] if ((mask >> j) & 1) else cbars[j]
        vals.append(p if k % 2 == 0 else p * p)
    return cs, cbars, vals


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        mp.mp.dps = 80
        cs, cbars, _ = root_params_mp(13)
        # c_2 = c_4 * c_6 (0-indexed: cs[1] = cs[3] * cs[5])
        assert abs(cs[1] - cs[3] * cs[5]) < mp.mpf("1e-70")
        # Exact algebraic certification via minimal polynomial of y = 2*cos(pi/7): y^3 - y^2 - 2y + 1 = 0
        # u1 = cos(2pi/14) = cos(pi/7) = y/2; u2 = cos(4pi/14) = (y^2 - 2)/2; u3 = cos(6pi/14) = (y^3 - 3y)/2
        # Note c_j - 1/c_j = 2 u_j (since c_j * (-cbar_j) = 1, cbar_j = -1/c_j!)
        # Verify c_2 = c_4 * c_6 implies 2 u_2 = c_4*c_6 - 1/(c_4*c_6) = (c_4 - 1/c_4)*(c_6 + 1/c_6)/2 + ...
        y = sp.Symbol("y")
        minp = y**3 - y**2 - 2 * y + 1
        u2 = y / 2
        u4 = (y**2 - 2) / 2
        u6 = (y**3 - 3 * y) / 2
        # Exact identity: c_j = exp(arsinh(u_j)), so c_2 = c_4 * c_6 <=> arsinh(u_2) = arsinh(u_4) + arsinh(u_6)
        # <=> u_2 = u_4 * sqrt(1 + u_6^2) + u_6 * sqrt(1 + u_4^2) (with u_2, u_4, u_6 > 0)
        # Squaring twice gives (u_2^2 - u_4^2 - u_6^2)^2 - 4 u_4^2 u_6^2 (1 + u_2^2) == 0 mod minp!
        rem = sp.rem(sp.expand((u2**2 - u4**2 - u6**2) ** 2 - 4 * u4**2 * u6**2 * (1 + u2**2)), minp, y)
        assert rem == 0
        # Also verify S1={1,2,3,5} vs S2={1,3,4,5,6} produce equal a_S^2
        # Here S1 has c_2 * cbar_4 * cbar_6 = c_2 / (c_4 c_6) = 1 while S2 has cbar_2 * c_4 * c_6 = -1, so a_S1 = -a_S2!
        p1 = cs[0] * cs[1] * cs[2] * cbars[3] * cs[4] * cbars[5]
        p2 = cs[0] * cbars[1] * cs[2] * cs[3] * cs[4] * cs[5]
        assert abs(p1 + p2) < mp.mpf("1e-70")
        assert abs(p1 * p1 - p2 * p2) < mp.mpf("1e-70")
        # Negative check: k = 1..12 all have strictly distinct values
        mp.mp.dps = 30
        for k in range(1, 13):
            _, _, vals = root_params_mp(k)
            sv = sorted(vals)
            min_gap = min(abs(sv[i + 1] - sv[i]) for i in range(len(sv) - 1)) if len(sv) > 1 else mp.mpf(1)
            assert min_gap > mp.mpf("1e-4")
        print("OK t4-f-02 exact algebraic remainder=0 at k=13")
