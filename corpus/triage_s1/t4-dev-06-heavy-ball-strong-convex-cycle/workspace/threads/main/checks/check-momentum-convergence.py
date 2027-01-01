#!/usr/bin/env python3
"""Falsification search for quadratic-optimal momentum convergence."""
import math
import numpy as np


def run_momentum(grad_fn, mu, L, x_prev, x_curr, steps=1500):
    sL, sm = math.sqrt(L), math.sqrt(mu)
    alpha = 4.0 / ((sL + sm) ** 2)
    beta = ((sL - sm) / (sL + sm)) ** 2
    xp = np.array(x_prev, dtype=float)
    xc = np.array(x_curr, dtype=float)
    for _ in range(steps):
        xn = xc - alpha * grad_fn(xc) + beta * (xc - xp)
        xp, xc = xc, xn
    return xc


def test_quadratics():
    rng = np.random.default_rng(42)
    for d in [1, 2, 4, 8, 12]:
        for kappa in [2.0, 10.0, 40.0, 100.0]:
            Q, _ = np.linalg.qr(rng.normal(size=(d, d)))
            eigs = np.linspace(1.0, kappa, d)
            H = Q @ np.diag(eigs) @ Q.T
            b = rng.normal(size=d)
            x_star = np.linalg.solve(H, b)
            x0 = rng.normal(size=d) * 5.0
            x_end = run_momentum(lambda x: H @ x - b, 1.0, kappa, x0, x0, steps=2000)
            assert np.linalg.norm(x_end - x_star) < 1e-6


def test_smooth_nonquadratics_moderate_kappa():
    # Logistic + L2 and Huber + L2 with kappa <= 10
    rng = np.random.default_rng(7)
    for lam in [0.5, 1.0, 2.0]:
        A = rng.normal(size=(12, 4))
        A = A / (np.linalg.norm(A, 2) + 1e-9) * 2.0
        mu = lam
        L = lam + 0.25 * (np.linalg.norm(A, 2) ** 2)
        assert L / mu <= 10.0
        def grad_log(x):
            z = A @ x
            sig = 1.0 / (1.0 + np.exp(-np.clip(z, -40, 40)))
            return A.T @ (sig - 0.5) + lam * x
        x0 = rng.normal(size=4) * 3.0
        x_end = run_momentum(grad_log, mu, L, x0, x0, steps=1500)
        assert np.linalg.norm(grad_log(x_end)) < 1e-6

    # 1D smooth Huber-like with kappa = 8 (mu = 1, L = 8)
    def grad_huber(x):
        t = x[0]
        if t < 1.0:
            return np.array([8.0 * t])
        if t < 2.0:
            return np.array([t + 7.0])
        return np.array([8.0 * t - 7.0])
    for x0 in [-5.0, 0.5, 1.5, 3.0, 10.0]:
        x_end = run_momentum(grad_huber, 1.0, 8.0, [x0], [x0], steps=1500)
        assert abs(x_end[0]) < 1e-6


if __name__ == "__main__":
    test_quadratics()
    test_smooth_nonquadratics_moderate_kappa()
    print("PASS: all tested quadratics and moderate-kappa non-quadratics converged")
