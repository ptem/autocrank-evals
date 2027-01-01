"""Falsification search over univariate and strongly positively correlated bivariate Gaussian maxima."""
import math
import mpmath as mp
import numpy as np
from scipy.stats import norm


def bivar_tail_prob(t, rho):
    # Exact P(X1 >= t, X2 >= t) for standard bivariate normal with corr rho:
    # int_t^infty phi(x) * Phi_bar((t - rho*x) / sqrt(1 - rho^2)) dx
    mp.mp.dps = 40
    t_mp = mp.mpf(t)
    r_mp = mp.mpf(rho)
    s_mp = mp.sqrt(1 - r_mp * r_mp)
    inv_s2 = mp.mpf(1) / mp.sqrt(2)

    def sf(z):
        return mp.mpf("0.5") * mp.erfc(z * inv_s2)

    def integrand(u):
        x = t_mp + u
        phi = mp.exp(-x * x / 2) / mp.sqrt(2 * mp.pi)
        return phi * sf((t_mp - r_mp * x) / s_mp)

    return mp.quad(integrand, [0, mp.inf])


def main():
    # 1. Exact d = 1 verification across thresholds c > 1 using log-space survival function
    for c in (1.5, 2.0, 2.5):
        I_C = c * c
        expected = 1.0 - I_C
        vals = []
        for log10_n in (6, 12, 24):
            log_n = log10_n * math.log(10.0)
            a_n = math.sqrt(2.0 * log_n)
            log_p1 = float(norm.logsf(c * a_n))
            vals.append((log_n + log_p1) / log_n)
        err = abs(vals[-1] - expected)
        assert err < 0.08, f"d=1 c={c} discrepancy: got {vals[-1]} vs {expected}"
        print(f"OK d=1 c={c}: rate(n=1e24)={vals[-1]:.4f}, predicted={expected:.4f}")

    # 2. Bivariate strongly positively correlated Gaussian (rho = 0.85, 0.90)
    mp.mp.dps = 40
    for rho in (0.85, 0.90):
        c = 1.8
        cov = np.array([[1.0, rho], [rho, 1.0]])
        inv_cov = np.linalg.inv(cov)
        x_star = np.array([c, c])
        I_C = float(x_star @ inv_cov @ x_star)
        expected = 1.0 - I_C
        n = mp.mpf("1e12")
        log_n = mp.log(n)
        t = c * mp.sqrt(2 * log_n)
        p_tail_both = bivar_tail_prob(t, rho)
        p_tail_one = mp.mpf("0.5") * mp.erfc(t / mp.sqrt(2))
        # Exact P(M_n >= (t, t)) = 1 - 2*(1 - p1)^n + (1 - 2*p1 + p12)^n
        # For n*p1 << 1, leading terms are n*p12 + n*(n-1)*p1^2
        p_max = n * p_tail_both + n * (n - 1) * (p_tail_one ** 2)
        rate = float(mp.log(p_max) / log_n)
        assert abs(rate - expected) < 0.25, f"d=2 rho={rho} discrepancy: {rate} vs {expected}"
        print(f"OK d=2 rho={rho} c={c}: rate(n=1e12)={rate:.4f}, predicted={expected:.4f}")
    print("Falsification search over univariate and strongly positively correlated Gaussians found no counterexamples.")


if __name__ == "__main__":
    main()
