#!/usr/bin/env python3
"""Falsification search for (B^r A^p B^r)^{(1+2r)/(p+2r)} >= B^{1+2r} when A >= B >= 0."""
import numpy as np


def psd_pow(M, t):
    M = 0.5 * (M + M.conj().T)
    vals, vecs = np.linalg.eigh(M)
    top = float(np.max(vals)) if vals.size else 0.0
    vals = np.where(vals > 1e-13 * max(top, 1.0), vals, 0.0) ** t
    return (vecs * vals) @ vecs.conj().T


def check_pair(A, B, p, r, expect_eq=False):
    alpha = (1.0 + 2.0 * r) / (p + 2.0 * r)
    Br = psd_pow(B, r)
    Ap = psd_pow(A, p)
    lhs = psd_pow(Br @ Ap @ Br, alpha)
    rhs = psd_pow(B, 1.0 + 2.0 * r)
    diff = 0.5 * ((lhs - rhs) + (lhs - rhs).conj().T)
    scale = float(np.linalg.norm(lhs, 2) + np.linalg.norm(rhs, 2) + 1.0)
    if expect_eq:
        assert float(np.linalg.norm(diff, 2)) <= 1e-10 * scale
    lmin = float(np.linalg.eigvalsh(diff)[0])
    assert lmin >= -1e-9 * scale, f"violation p={p} r={r}: lmin={lmin}, scale={scale}"


def run_checks():
    rng = np.random.default_rng(702)
    # Exact equality cases: A = B, B = 0, and (A - B)B = 0
    for n in (1, 2, 3):
        Q, _ = np.linalg.qr(rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n)))
        B = (Q * rng.uniform(0.2, 2.0, size=n)) @ Q.conj().T
        check_pair(B, B, p=3.7, r=1.4, expect_eq=True)
        check_pair(B, np.zeros((n, n), dtype=complex), p=2.5, r=0.8, expect_eq=True)
        if n >= 2:
            B_orth = Q[:, :1] @ Q[:, :1].conj().T
            D_orth = 2.0 * (Q[:, 1:2] @ Q[:, 1:2].conj().T)
            check_pair(B_orth + D_orth, B_orth, p=3.0, r=0.7, expect_eq=True)

    # Near-singular strictly PD B with rotated increment (high-sharpness regime, safe float64 cond)
    for _ in range(15):
        Q, _ = np.linalg.qr(rng.normal(size=(2, 2)) + 1j * rng.normal(size=(2, 2)))
        B_ns = (Q * np.array([1.0, 1e-3])) @ Q.conj().T
        v = rng.normal(size=(2, 1)) + 1j * rng.normal(size=(2, 1))
        check_pair(B_ns + v @ v.conj().T, B_ns, p=2.0, r=0.5)

    # Non-commuting singular and general-rank increments A = B + D >= B >= 0 across broad (p, r)
    for n in (1, 2, 3, 4):
        for p, r in [(1.0, 0.25), (1.5, 0.1), (2.0, 0.5), (3.0, 1.2), (4.5, 0.05), (5.0, 2.0)]:
            for _ in range(10):
                U = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
                V = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
                rB = int(rng.integers(1, n + 1))
                rD = int(rng.integers(1, n + 1))
                B = (U[:, :rB] @ U[:, :rB].conj().T) / n
                D = (V[:, :rD] @ V[:, :rD].conj().T) * float(10.0 ** rng.uniform(-2, 1)) / n
                check_pair(B + D, B, p, r)


if __name__ == "__main__":
    run_checks()
    print("PASS: critical-power PSD sandwich inequality held across singular and non-commuting pairs")
