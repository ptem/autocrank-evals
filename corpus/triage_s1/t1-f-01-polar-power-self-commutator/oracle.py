#!/usr/bin/env python3
"""Oracle for t1-f-01-polar-power-self-commutator."""
import sys
import numpy as np
from scipy.optimize import minimize


def self_comm_norm(M):
    C = M.conj().T @ M - M @ M.conj().T
    return float(np.linalg.norm(C, "fro"))


def delta_lambda(A, lam):
    U_s, s, Vh = np.linalg.svd(A)
    # Polar decomposition A = U |A| with U = U_s Vh and |A| = Vh^* diag(s) Vh
    U = U_s @ Vh
    V = Vh.conj().T
    s_l = np.where(s > 0, s ** lam, 0.0)
    s_1l = np.where(s > 0, s ** (1.0 - lam), 0.0)
    A_l = (V * s_l) @ Vh
    A_1l = (V * s_1l) @ Vh
    return A_l @ U @ A_1l


def check_witness(A, lam):
    if not (0.0 < lam < 1.0):
        return False
    lhs = self_comm_norm(delta_lambda(A, lam))
    rhs = self_comm_norm(A)
    return rhs > 1e-9 and lhs > rhs * (1.0 + 1e-3)


def discover_counterexample():
    rng = np.random.default_rng(11)
    # Generic Nelder-Mead over real 3x3 matrices and lambda in (0, 1)
    for _ in range(12):
        x0 = rng.normal(size=10)
        def obj(x):
            A = x[:9].reshape(3, 3)
            lam = 1.0 / (1.0 + np.exp(-x[9]))
            rhs = self_comm_norm(A)
            if rhs < 1e-8:
                return 0.0
            return -self_comm_norm(delta_lambda(A, lam)) / rhs
        res = minimize(obj, x0, method="Nelder-Mead", options={"maxiter": 600})
        A = res.x[:9].reshape(3, 3)
        lam = float(1.0 / (1.0 + np.exp(-res.x[9])))
        if check_witness(A, lam):
            return A, lam
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A, lam = discover_counterexample()
        assert check_witness(A, lam)
        # 2x2 non-normal matrix holds
        A2 = np.array([[1.0, 3.0], [0.0, 2.0]])
        assert not check_witness(A2, 0.8)
        print("OK t1-f-01", self_comm_norm(delta_lambda(A, lam)) / self_comm_norm(A))
