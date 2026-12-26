#!/usr/bin/env python3
"""Oracle for t1-f-05-exterior-convex-map-combination."""
import cmath
import math
import sys
import numpy as np


def sc_eval(z, zetas, alphas):
    # F'(z) = prod (1 - zeta_j / z)^{alpha_j}
    # z F''(z)/F'(z) = sum alpha_j * zeta_j / (z - zeta_j)
    fp = 1.0 + 0.0j
    logd = 0.0 + 0.0j
    for ze, al in zip(zetas, alphas):
        fp *= (1.0 - ze / z) ** al
        logd += al * ze / (z - ze)
    fpp = fp * (logd / z)
    return fp, fpp


def valid_sc_params(zetas, alphas):
    if abs(sum(alphas) - 2.0) > 1e-9 or any(a <= 0 for a in alphas):
        return False
    if any(abs(abs(ze) - 1.0) > 1e-9 for ze in zetas):
        return False
    # Zero residue for 1/z term in F'(z): sum alpha_j zeta_j = 0
    return abs(sum(a * ze for a, ze in zip(alphas, zetas))) < 1e-9


def check_witness(z0, zetas1, alphas1, zetas2, alphas2, lam):
    if abs(z0) <= 1.0 + 1e-6 or not (0.0 < lam < 1.0):
        return False
    if not (valid_sc_params(zetas1, alphas1) and valid_sc_params(zetas2, alphas2)):
        return False
    fp1, fpp1 = sc_eval(z0, zetas1, alphas1)
    fp2, fpp2 = sc_eval(z0, zetas2, alphas2)
    hp = lam * fp1 + (1.0 - lam) * fp2
    hpp = lam * fpp1 + (1.0 - lam) * fpp2
    if abs(hp) < 1e-9:
        return False
    val = (1.0 + z0 * hpp / hp).real
    return val < -1e-2


def discover_counterexample():
    rng = np.random.default_rng(19)
    for _ in range(500):
        # Random valid triangle with side lengths (a1, a2, a3) summing to 2
        a1 = rng.uniform(0.65, 0.95)
        a2 = rng.uniform(0.65, 0.95)
        a3 = 2.0 - a1 - a2
        if not (0.1 < a3 < a1 + a2 - 0.05 and a1 < a2 + a3 - 0.05 and a2 < a1 + a3 - 0.05):
            continue
        c2 = (a3 * a3 - a1 * a1 - a2 * a2) / (2.0 * a1 * a2)
        c3 = (a2 * a2 - a1 * a1 - a3 * a3) / (2.0 * a1 * a3)
        if abs(c2) >= 1 or abs(c3) >= 1:
            continue
        th2 = math.acos(c2)
        th3 = -math.acos(c3)
        z1 = [1.0 + 0j, cmath.exp(1j * th2), cmath.exp(1j * th3)]
        rot = cmath.exp(1j * rng.uniform(0.3, 2.8))
        z2 = [rot * z for z in z1]
        alphas = [a1, a2, a3]
        for th in np.linspace(0, 2 * np.pi, 180, endpoint=False):
            z0 = 1.015 * cmath.exp(1j * th)
            if check_witness(z0, z1, alphas, z2, alphas, 0.5):
                return z0, z1, alphas, z2, alphas, 0.5
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        z0, z1, a1, z2, a2, lam = discover_counterexample()
        assert check_witness(z0, z1, a1, z2, a2, lam)
        # Identical maps F = G always stay in C(Delta^*)
        assert not check_witness(z0, z1, a1, z1, a1, 0.5)
        print("OK t1-f-05", z0)
