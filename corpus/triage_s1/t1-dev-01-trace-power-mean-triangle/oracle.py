#!/usr/bin/env python3
"""Oracle for t1-dev-01-trace-power-mean-triangle."""
import sys
import numpy as np


def mat_pow(H, alpha):
    w, v = np.linalg.eigh(H)
    if np.any(w <= 0):
        raise ValueError("not PD")
    return (v * (w ** alpha)) @ v.conj().T


def d_p(A, B, p):
    Ap = mat_pow(A, p / 4.0)
    Bp = mat_pow(B, p / 2.0)
    M = Ap @ Bp @ Ap
    M = 0.5 * (M + M.conj().T)
    w = np.linalg.eigvalsh(M)
    val = 0.5 * (np.trace(A).real + np.trace(B).real) - np.sum(np.maximum(w, 0.0) ** (1.0 / p))
    return float(np.sqrt(max(val, 0.0)))


def check_witness(A, B, C, p):
    if not (0.0 < p < 1.0):
        return False
    for X in (A, B, C):
        if not np.allclose(X, X.conj().T, atol=1e-10):
            return False
        if np.min(np.linalg.eigvalsh(X)) <= 1e-9:
            return False
    lhs = d_p(A, C, p)
    rhs = d_p(A, B, p) + d_p(B, C, p)
    return lhs > rhs + 1e-3


def discover_counterexample():
    rng = np.random.default_rng(42)
    p = 0.5
    for _ in range(4000):
        mats = []
        for _ in range(3):
            th = rng.uniform(0, np.pi)
            c, s = np.cos(th), np.sin(th)
            U = np.array([[c, -s], [s, c]])
            l1 = 10.0 ** rng.uniform(-1, 3)
            l2 = 10.0 ** rng.uniform(-1, 3)
            mats.append(U @ np.diag([l1, l2]) @ U.T)
        if check_witness(mats[0], mats[1], mats[2], p):
            return mats[0], mats[1], mats[2], p
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A, B, C, p = discover_counterexample()
        assert check_witness(A, B, C, p)
        # Diagonal commuting case must hold
        assert not check_witness(np.diag([1.0, 4.0]), np.diag([2.0, 9.0]), np.diag([5.0, 1.0]), 0.5)
        print("OK t1-dev-01", d_p(A, C, p), d_p(A, B, p) + d_p(B, C, p))
