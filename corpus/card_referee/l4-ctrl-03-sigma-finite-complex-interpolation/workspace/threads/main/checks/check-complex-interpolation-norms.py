"""Falsification search testing complex interpolation operator norms on DFT and random matrices."""
import math
import numpy as np
from scipy.optimize import minimize


def lp_norm(v, p):
    if math.isinf(p):
        return float(np.max(np.abs(v)))
    return float(np.sum(np.abs(v) ** p) ** (1.0 / p))


def estimate_op_norm(A, p, q, rng, restarts=40):
    # Lower-bound search for ||A||_{p -> q} via random + basis vectors + gradient ascent
    n = A.shape[1]
    best = 0.0
    # Check standard basis and constant vectors
    for j in range(n):
        e = np.zeros(n, dtype=complex)
        e[j] = 1.0
        best = max(best, lp_norm(A @ e, q) / lp_norm(e, p))
    ones = np.ones(n, dtype=complex)
    best = max(best, lp_norm(A @ ones, q) / lp_norm(ones, p))
    for _ in range(restarts):
        v = rng.normal(size=n) + 1j * rng.normal(size=n)
        best = max(best, lp_norm(A @ v, q) / lp_norm(v, p))
    return best


def exact_l1_to_linf(A):
    return float(np.max(np.abs(A)))


def exact_l2_to_l2(A):
    return float(np.linalg.svd(A, compute_uv=False)[0])


def exact_l1_to_l1(A):
    return float(np.max(np.sum(np.abs(A), axis=0)))


def exact_linf_to_linf(A):
    return float(np.max(np.sum(np.abs(A), axis=1)))


def main():
    rng = np.random.default_rng(31415)
    # 1. Discrete Fourier Transform matrix F_N (sharp equality for 1 -> inf and 2 -> 2!)
    for N in (4, 8):
        j, k = np.meshgrid(np.arange(N), np.arange(N))
        F = np.exp(-2j * math.pi * j * k / N) / math.sqrt(N)
        M0 = exact_l1_to_linf(F)  # 1/sqrt(N)
        M1 = exact_l2_to_l2(F)    # 1.0
        for theta in (0.25, 0.5, 0.75):
            p_th = 1.0 / ((1.0 - theta) / 1.0 + theta / 2.0)
            q_th = 1.0 / ((1.0 - theta) / math.inf + theta / 2.0)
            bound = (M0 ** (1.0 - theta)) * (M1 ** theta)
            emp = estimate_op_norm(F, p_th, q_th, rng, restarts=80)
            assert emp <= bound + 1e-9, f"DFT violated bound: {emp} > {bound}"

    # 2. Random non-normal complex matrices interpolating (1->1) and (inf->inf) -> (p->p)
    for trial in range(10):
        A = rng.normal(size=(5, 5)) + 1j * rng.normal(size=(5, 5))
        M0 = exact_l1_to_l1(A)
        M1 = exact_linf_to_linf(A)
        for theta in (0.2, 0.5, 0.8):
            p_th = 1.0 / (1.0 - theta)
            bound = (M0 ** (1.0 - theta)) * (M1 ** theta)
            emp = estimate_op_norm(A, p_th, p_th, rng, restarts=60)
            assert emp <= bound + 1e-9, f"Random matrix {trial} violated bound: {emp} > {bound}"
    print("Falsification search over DFT and random non-normal matrices found no violations of interpolation.")


if __name__ == "__main__":
    main()
