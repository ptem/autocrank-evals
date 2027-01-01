#!/usr/bin/env python3
import math
import sys
from scipy.integrate import quad


def fi_bimodal_single(mu, var, t=0.0):
    v = var + t
    def integrand(x):
        rho = math.exp(-0.5 * (x - mu) ** 2 / v) / math.sqrt(2.0 * math.pi * v)
        if rho < 1e-300:
            return 0.0
        # score(rho) - score(nu) = -(x-mu)/v - [w1*(-(x+mu)/v) + w2*(-(x-mu)/v)]
        # = w1 * (2*mu / v), where w1 = 1 / (1 + exp(2*mu*x / v))
        arg = 2.0 * mu * x / v
        if arg > 700:
            w1 = 0.0
        elif arg < -700:
            w1 = 1.0
        else:
            w1 = 1.0 / (1.0 + math.exp(arg))
        diff = w1 * (2.0 * mu / v)
        return rho * diff * diff
    val, _ = quad(integrand, mu - 10.0 * math.sqrt(v), mu + 10.0 * math.sqrt(v), epsabs=1e-12, epsrel=1e-11)
    return val


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        fi0 = fi_bimodal_single(2.5, 0.25, t=0.0)
        fi2 = fi_bimodal_single(2.5, 0.25, t=2.0)
        assert fi0 < 1e-3 and fi2 > 0.15 and fi2 > 1000.0 * fi0
        # Negative check: Gaussian nu=N(0,1), rho=N(1, 0.5): closed-form FI(N(m,v1) || N(0,v2))
        # = m^2/v2^2 + v1*(1/v1 - 1/v2)^2, strictly decreasing in t
        def fi_gauss(m, v1, v2, t):
            a, b = v1 + t, v2 + t
            return (m ** 2) / (b ** 2) + a * ((1.0 / a) - (1.0 / b)) ** 2
        assert fi_gauss(1.0, 0.5, 1.0, 1.0) < fi_gauss(1.0, 0.5, 1.0, 0.0)
        print("OK t4-dev-02", fi0, fi2)
