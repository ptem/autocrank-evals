#!/usr/bin/env python3
"""Falsification search for midpoint convexity of tr((A^2 + B^2)^{1/2}) on complex PSD matrices."""
import numpy as np


def tr_sqrt_sum_sq(A, B):
    M = A @ A + B @ B
    M = 0.5 * (M + M.conj().T)
    eigs = np.linalg.eigvalsh(M)
    top = float(np.max(eigs)) if eigs.size else 0.0
    eigs = np.where(eigs > 1e-13 * max(top, 1.0), eigs, 0.0)
    return float(np.sum(np.sqrt(eigs)))


def rand_psd(rng, n, rank=None, cond_log10=0.0):
    r = n if rank is None else rank
    Q, _ = np.linalg.qr(rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n)))
    if cond_log10 > 0.0 and r >= 2:
        vals = np.geomspace(10.0 ** (-cond_log10), 1.0, r)
    else:
        vals = rng.uniform(0.1, 2.0, size=r)
    return (Q[:, :r] * vals) @ Q[:, :r].conj().T


def check_quad(A1, A2, B1, B2):
    lhs = tr_sqrt_sum_sq(0.5 * (A1 + A2), 0.5 * (B1 + B2))
    rhs = 0.5 * (tr_sqrt_sum_sq(A1, B1) + tr_sqrt_sum_sq(A2, B2))
    assert lhs <= rhs + 1e-10 * (1.0 + rhs), f"violation: {lhs} > {rhs}"


def run_checks():
    rng = np.random.default_rng(701)
    # Exact equality: proportional pairs and rank-1 orthogonal supports
    for n in (2, 3, 4):
        A1, B1 = rand_psd(rng, n, rank=1), rand_psd(rng, n, rank=1)
        lhs = tr_sqrt_sum_sq(0.5 * (A1 + 2.5 * A1), 0.5 * (B1 + 2.5 * B1))
        rhs = 0.5 * (tr_sqrt_sum_sq(A1, B1) + tr_sqrt_sum_sq(2.5 * A1, 2.5 * B1))
        assert abs(lhs - rhs) < 1e-10 * (1.0 + rhs)
        Q, _ = np.linalg.qr(rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n)))
        u, v = Q[:, :1], Q[:, 1:2]
        Pu, Pv = u @ u.conj().T, v @ v.conj().T
        lhs_o = tr_sqrt_sum_sq(0.5 * (Pu + 3.0 * Pv), 0.5 * (2.0 * Pu + 4.0 * Pv))
        rhs_o = 0.5 * (tr_sqrt_sum_sq(Pu, 2.0 * Pu) + tr_sqrt_sum_sq(3.0 * Pv, 4.0 * Pv))
        assert abs(lhs_o - rhs_o) < 1e-10 * (1.0 + rhs_o)

    # Non-commuting full-rank, singular, rank-1, and intra-matrix ill-conditioned complex PSD tuples across n = 1..6
    for n in (1, 2, 3, 4, 6):
        for _ in range(30):
            ranks = [int(rng.integers(1, n + 1)) for _ in range(4)]
            conds = [float(rng.choice([0.0, 2.0, 4.0])) for _ in range(4)]
            mats = [
                rand_psd(rng, n, rank=ranks[i], cond_log10=conds[i]) * float(10.0 ** rng.uniform(-2, 2))
                for i in range(4)
            ]
            check_quad(mats[0], mats[1], mats[2], mats[3])

    # Zero-matrix edge cases
    Z = np.zeros((3, 3), dtype=complex)
    A = rand_psd(rng, 3)
    check_quad(Z, A, A, Z)


if __name__ == "__main__":
    run_checks()
    print("PASS: midpoint convexity of tr((A^2 + B^2)^{1/2}) held across rank-1, singular, and ill-conditioned complex PSD tuples")
