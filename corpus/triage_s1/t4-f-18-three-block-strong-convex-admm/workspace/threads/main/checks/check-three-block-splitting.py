#!/usr/bin/env python3
"""Falsification search for direct 3-block sequential augmented Lagrangian splitting."""
import numpy as np


def run_three_block(A, mu, beta, steps=600):
    # A is (m, 3), f_i(x_i) = 0.5 * mu * x_i^2, b = 0
    a1, a2, a3 = A[:, 0], A[:, 1], A[:, 2]
    d1 = mu + beta * float(a1 @ a1)
    d2 = mu + beta * float(a2 @ a2)
    d3 = mu + beta * float(a3 @ a3)
    x = np.array([1.0, -0.7, 0.4])
    lam = np.ones(A.shape[0]) * 0.5
    for _ in range(steps):
        x[0] = (float(a1 @ lam) - beta * float(a1 @ (a2 * x[1] + a3 * x[2]))) / d1
        x[1] = (float(a2 @ lam) - beta * float(a2 @ (a1 * x[0] + a3 * x[2]))) / d2
        x[2] = (float(a3 @ lam) - beta * float(a3 @ (a1 * x[0] + a2 * x[1]))) / d3
        lam = lam - beta * (A @ x)
    return float(np.linalg.norm(x))


def test_two_block():
    rng = np.random.default_rng(10)
    for beta in [0.1, 1.0, 20.0]:
        for _ in range(15):
            A = rng.normal(size=(3, 2))
            a1, a2 = A[:, 0], A[:, 1]
            mu = 0.05
            x = np.array([1.0, -1.0])
            lam = np.ones(3)
            for _ in range(800):
                x[0] = (float(a1 @ lam) - beta * float(a1 @ (a2 * x[1]))) / (mu + beta * float(a1 @ a1))
                x[1] = (float(a2 @ lam) - beta * float(a2 @ (a1 * x[0]))) / (mu + beta * float(a2 @ a2))
                lam = lam - beta * (A @ x)
            assert np.linalg.norm(x) < 1e-5


def test_orthogonal_and_small_beta_three_block():
    rng = np.random.default_rng(21)
    # Orthogonal columns in R^3 for arbitrary large beta
    for beta in [0.5, 5.0, 50.0]:
        Q, _ = np.linalg.qr(rng.normal(size=(3, 3)))
        assert run_three_block(Q, mu=0.05, beta=beta, steps=800) < 1e-6

    # General well-conditioned coupled 3x3 matrices with small penalty beta/mu <= 0.25
    for _ in range(25):
        A = rng.normal(size=(3, 3))
        if np.linalg.cond(A) < 5.0:
            assert run_three_block(A, mu=1.0, beta=0.25, steps=1500) < 1e-5


if __name__ == "__main__":
    test_two_block()
    test_orthogonal_and_small_beta_three_block()
    print("PASS: all 2-block, orthogonal 3-block, and small-beta 3-block instances converged")
