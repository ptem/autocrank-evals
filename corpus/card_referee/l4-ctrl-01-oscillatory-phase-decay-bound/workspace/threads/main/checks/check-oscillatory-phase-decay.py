"""Sanity check: numerically verify |int_a^b exp(i lambda phi(x)) dx| <= (2^{k+1} - 2) lambda^{-1/k}."""
import math
import numpy as np
from scipy.integrate import quad


def osc_integral_abs(phi, lam, a, b):
    re, _ = quad(lambda x: math.cos(lam * phi(x)), a, b, limit=400, epsabs=1e-10, epsrel=1e-10)
    im, _ = quad(lambda x: math.sin(lam * phi(x)), a, b, limit=400, epsabs=1e-10, epsrel=1e-10)
    return math.hypot(re, im)


def main():
    # k = 1 sharp case: phi(x) = x on [0, pi], lam = 1 -> exact |int_0^pi e^{ix} dx| = 2 = c_1 * 1^{-1}
    val_sharp = osc_integral_abs(lambda x: x, 1.0, 0.0, math.pi)
    assert abs(val_sharp - 2.0) < 1e-8, f"Sharp k=1 mismatch: {val_sharp}"

    tests = [
        (1, lambda x: x + 0.2 * x * x, 0.0, 2.0, [1.0, 5.0, 20.0]),
        (2, lambda x: 0.5 * x * x + 0.1 * x, -1.5, 2.0, [1.0, 10.0, 50.0]),
        (2, lambda x: 0.5 * x * x + 3.0 * x, 0.0, 2.0, [2.0, 15.0]),  # Case 2: phi' never vanishes
        (3, lambda x: (x ** 3) / 6.0 - 0.5 * x, -2.0, 2.0, [1.0, 10.0, 40.0]),
        (4, lambda x: (x ** 4) / 24.0 + 0.2 * x * x, -1.5, 1.5, [1.0, 12.0, 60.0]),
    ]
    for k, phi, a, b, lams in tests:
        c_k = (2 ** (k + 1)) - 2
        for lam in lams:
            lhs = osc_integral_abs(phi, lam, a, b)
            rhs = c_k * (lam ** (-1.0 / k))
            assert lhs <= rhs + 1e-7, f"Failed k={k}, lam={lam}: {lhs} > {rhs}"
    print("OK: sharp oscillatory decay bound c_k = 2^{k+1} - 2 verified for k=1..4 (tight at k=1, lam=1).")


if __name__ == "__main__":
    main()
