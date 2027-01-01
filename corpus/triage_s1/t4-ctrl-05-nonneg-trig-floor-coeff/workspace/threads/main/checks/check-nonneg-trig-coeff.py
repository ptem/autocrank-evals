#!/usr/bin/env python3
"""Falsification search for |c_k| <= c_0 * cos(pi / (floor(n/k) + 2)) on nonnegative trig polynomials."""
import math
import numpy as np


def autocorr_coeffs(z):
    # Every nonnegative trig polynomial of degree <= n has the form |sum_{j=0}^n z_j e^{i j theta}|^2
    # Its k-th Fourier coefficient (k >= 0) is c_k = sum_{j=0}^{n-k} z_{j+k} * conj(z_j).
    n = len(z) - 1
    c0 = float(np.sum(np.abs(z) ** 2))
    ck = [complex(np.vdot(z[: n + 1 - k], z[k:])) for k in range(1, n + 1)]
    return c0, ck


def run_checks():
    # 1. Exact equality verification across divisible and non-divisible (n, k)
    for n, k in [(3, 1), (3, 2), (5, 2), (7, 3), (8, 3), (10, 4)]:
        m = n // k
        z = np.zeros(n + 1, dtype=complex)
        for r in range(m + 1):
            z[r * k] = math.sin((r + 1) * math.pi / (m + 2))
        c0, ck = autocorr_coeffs(z)
        bound = math.cos(math.pi / (m + 2))
        assert abs(abs(ck[k - 1]) / c0 - bound) < 1e-12

    # 2. Random complex trigonometric polynomials with full harmonics (explicitly targeting k not dividing n)
    rng = np.random.default_rng(705)
    for n in range(1, 11):
        for _ in range(80):
            z = rng.normal(size=n + 1) + 1j * rng.normal(size=n + 1)
            c0, ck = autocorr_coeffs(z)
            for k in range(1, n + 1):
                bound = c0 * math.cos(math.pi / (n // k + 2))
                assert abs(ck[k - 1]) <= bound + 1e-11 * c0

    # 3. Perturbed extremal polynomials at non-divisible pairs (5, 2) and (7, 3) with nonzero other harmonics
    for n, k in [(5, 2), (7, 3)]:
        m = n // k
        z_base = np.zeros(n + 1, dtype=complex)
        for r in range(m + 1):
            z_base[r * k] = math.sin((r + 1) * math.pi / (m + 2))
        for eps in [1e-3, 1e-1, 0.5]:
            for _ in range(40):
                z = z_base + eps * (rng.normal(size=n + 1) + 1j * rng.normal(size=n + 1))
                c0, ck = autocorr_coeffs(z)
                bound = c0 * math.cos(math.pi / (m + 2))
                assert abs(ck[k - 1]) <= bound + 1e-11 * c0


if __name__ == "__main__":
    run_checks()
    print("PASS: exact sine-window equality and perturbed non-divisible harmonic tests held")
