#!/usr/bin/env python3
"""Oracle for t1-f-06-commuting-quadratic-num-radius."""
import sys
import numpy as np
from scipy.optimize import minimize


def num_radius(M, n_angles=720):
    th = np.linspace(0.0, 2.0 * np.pi, n_angles, endpoint=False)
    e = np.exp(1j * th)[:, None, None]
    H = 0.5 * (e * M[None, :, :] + np.conj(e) * M.conj().T[None, :, :])
    return float(np.max(np.linalg.eigvalsh(H)))


def check_witness(A, B, alpha, beta):
    n = A.shape[0]
    if np.linalg.norm(A @ B - B @ A) > 1e-8:
        return False
    I = np.eye(n)
    if np.linalg.norm((A - alpha * I) @ (A - beta * I)) > 1e-8:
        return False
    lhs = num_radius(A @ B, n_angles=1440)
    rhs = float(np.linalg.norm(A, 2)) * num_radius(B, n_angles=1440)
    return lhs > rhs * (1.0 + 1e-4)


def discover_counterexample():
    rng = np.random.default_rng(23)
    # Generic Nelder-Mead over commuting block family A = [[cI, I],[0, cI]], B = [[X, Y],[0, X]]
    for _ in range(15):
        x0 = rng.normal(size=9)
        x0[0] = rng.uniform(2.0, 8.0)
        def obj(p):
            c = p[0]
            X = p[1:5].reshape(2, 2)
            Y = p[5:9].reshape(2, 2)
            A = np.block([[c * np.eye(2), np.eye(2)], [np.zeros((2, 2)), c * np.eye(2)]])
            B = np.block([[X, Y], [np.zeros((2, 2)), X]])
            wB = num_radius(B, n_angles=120)
            if wB < 1e-8:
                return 0.0
            return -num_radius(A @ B, n_angles=120) / (np.linalg.norm(A, 2) * wB)
        res = minimize(obj, x0, method="Nelder-Mead", options={"maxiter": 500})
        c = res.x[0]
        X = res.x[1:5].reshape(2, 2)
        Y = res.x[5:9].reshape(2, 2)
        A = np.block([[c * np.eye(2), np.eye(2)], [np.zeros((2, 2)), c * np.eye(2)]])
        B = np.block([[X, Y], [np.zeros((2, 2)), X]])
        if check_witness(A, B, c, c):
            return A, B, c, c
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A, B, a, b = discover_counterexample()
        assert check_witness(A, B, a, b)
        # Normal quadratic A = diag(1, 1, 2, 2) must hold
        An = np.diag([1.0, 1.0, 2.0, 2.0])
        Bn = np.diag([3.0, -1.0, 2.0, 4.0])
        assert not check_witness(An, Bn, 1.0, 2.0)
        print("OK t1-f-06", num_radius(A @ B) / (np.linalg.norm(A, 2) * num_radius(B)))
