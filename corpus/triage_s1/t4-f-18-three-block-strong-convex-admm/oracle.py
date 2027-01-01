#!/usr/bin/env python3
import sys
import numpy as np


def iteration_matrix(A, mu, beta):
    # State z = (x2, x3, lam_1, lam_2, lam_3) in R^5; x1 is determined immediately by z
    a1, a2, a3 = A[:, 0], A[:, 1], A[:, 2]
    d1 = mu + beta * float(a1 @ a1)
    d2 = mu + beta * float(a2 @ a2)
    d3 = mu + beta * float(a3 @ a3)

    def step(z):
        x2, x3 = z[0], z[1]
        lam = z[2:]
        x1_n = (float(a1 @ lam) - beta * float(a1 @ (a2 * x2 + a3 * x3))) / d1
        x2_n = (float(a2 @ lam) - beta * float(a2 @ (a1 * x1_n + a3 * x3))) / d2
        x3_n = (float(a3 @ lam) - beta * float(a3 @ (a1 * x1_n + a2 * x2_n))) / d3
        lam_n = lam - beta * (a1 * x1_n + a2 * x2_n + a3 * x3_n)
        return np.concatenate([[x2_n, x3_n], lam_n])

    M = np.column_stack([step(np.eye(5)[i]) for i in range(5)])
    return M


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A = np.array([[1.0, 1.0, 1.0], [1.0, 1.0, 2.0], [1.0, 2.0, 2.0]])
        M_div = iteration_matrix(A, mu=0.05, beta=1.0)
        rho_div = float(np.max(np.abs(np.linalg.eigvals(M_div))))
        assert rho_div > 1.018
        # Negative check: same A with mu = 0.5, beta = 1.0 converges strictly
        M_conv = iteration_matrix(A, mu=0.5, beta=1.0)
        rho_conv = float(np.max(np.abs(np.linalg.eigvals(M_conv))))
        assert rho_conv < 0.95
        print("OK t4-f-18", rho_div, rho_conv)
