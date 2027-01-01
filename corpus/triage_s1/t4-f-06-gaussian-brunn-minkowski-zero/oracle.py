#!/usr/bin/env python3
import math
import sys
from scipy.integrate import quad


def phi(x):
    return math.exp(-0.5 * x * x) / math.sqrt(2.0 * math.pi)


def Phi(x):
    return 0.5 * (1.0 + math.erf(x / math.sqrt(2.0)))


def cone_gauss_measure(slope, shift):
    # gamma_2({(x, y) : y >= slope*|x| - shift}) = 2 * int_0^inf phi(x) * (1 - Phi(slope*x - shift)) dx
    # = 2 * int_0^inf phi(x) * Phi(shift - slope*x) dx
    val, _ = quad(lambda x: 2.0 * phi(x) * Phi(shift - slope * x), 0.0, 12.0, epsabs=1e-13, epsrel=1e-12)
    return val


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        lam = 0.2
        gA = cone_gauss_measure(10.0, 0.0)
        gB = cone_gauss_measure(10.0, 1.0)
        gM = cone_gauss_measure(10.0, lam)
        lhs = math.sqrt(gM)
        rhs = (1.0 - lam) * math.sqrt(gA) + lam * math.sqrt(gB)
        assert lhs < rhs - 3.5e-4
        # Negative check: origin-symmetric squares [-a, a]^2 and [-b, b]^2 satisfy it
        a, b = 0.5, 1.8
        m = (1.0 - lam) * a + lam * b
        sA = (2.0 * Phi(a) - 1.0) ** 2
        sB = (2.0 * Phi(b) - 1.0) ** 2
        sM = (2.0 * Phi(m) - 1.0) ** 2
        assert math.sqrt(sM) >= (1.0 - lam) * math.sqrt(sA) + lam * math.sqrt(sB) - 1e-12
        print("OK t4-f-06", lhs, rhs, lhs - rhs)
