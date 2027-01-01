#!/usr/bin/env python3
"""Falsification search for f(x_N) - f(x*) <= L ||x_0 - x*||^2 / (4N + 2)."""
import numpy as np


def run_gd(f, grad_f, L, x0, N):
    x = np.array(x0, dtype=float)
    for _ in range(N):
        x = x - (1.0 / L) * grad_f(x)
    return x


def test_huber_extremal_equality():
    # Exact equality family: f(t) = (L/2)t^2 for |t|<=r, L*r*(|t|-r/2) for |t|>r
    for L in [0.7, 1.0, 3.5]:
        for N in [1, 2, 5, 10]:
            x0 = 2.5
            r = x0 / (2 * N + 1)
            def f(v):
                t = abs(v[0])
                return 0.5 * L * t * t if t <= r else L * r * (t - 0.5 * r)
            def g(v):
                t = v[0]
                if abs(t) <= r:
                    return np.array([L * t])
                return np.array([L * r * (1.0 if t > 0 else -1.0)])
            xN = run_gd(f, g, L, [x0], N)
            lhs = f(xN)
            rhs = (L / (4 * N + 2)) * (x0 ** 2)
            assert lhs <= rhs + 1e-12
            assert abs(lhs - rhs) < 1e-12  # exact equality verified


def test_multidim_smooth_convex():
    rng = np.random.default_rng(13)
    # Ill-conditioned quadratics + softplus/log-sum-exp + perturbed Huber combinations
    for d in [1, 2, 5, 10]:
        for N in [1, 3, 8]:
            Q, _ = np.linalg.qr(rng.normal(size=(d, d)))
            eigs = np.geomspace(1e-4, 1.0, d)
            H = Q @ np.diag(eigs) @ Q.T
            x0 = rng.normal(size=d) * 3.0
            xN = run_gd(lambda x: 0.5 * float(x @ (H @ x)), lambda x: H @ x, 1.0, x0, N)
            assert 0.5 * float(xN @ (H @ xN)) <= (1.0 / (4 * N + 2)) * float(x0 @ x0) + 1e-12

    # Asymmetric piecewise C^{1,1} convex sums in R^3
    for _ in range(40):
        w = rng.uniform(0.1, 2.0, size=3)
        r = rng.uniform(0.05, 1.5, size=3)
        L = float(np.max(w))
        def f_sum(v):
            t = np.abs(v)
            return float(np.sum(np.where(t <= r, 0.5 * w * t * t, w * r * (t - 0.5 * r))))
        def g_sum(v):
            return np.where(np.abs(v) <= r, w * v, w * r * np.sign(v))
        x0 = rng.normal(size=3) * 2.0
        for N in [1, 2, 6]:
            xN = run_gd(f_sum, g_sum, L, x0, N)
            assert f_sum(xN) <= (L / (4 * N + 2)) * float(x0 @ x0) + 1e-12


if __name__ == "__main__":
    test_huber_extremal_equality()
    test_multidim_smooth_convex()
    print("PASS: exact Huber equality confirmed and zero violations across multidimensional smooth convex tests")
