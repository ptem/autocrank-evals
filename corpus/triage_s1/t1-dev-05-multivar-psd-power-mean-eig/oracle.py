#!/usr/bin/env python3
"""Oracle for t1-dev-05-multivar-psd-power-mean-eig."""
import sys
import numpy as np


def mat_pow(A, p):
    w, v = np.linalg.eigh(A)
    return (v * (np.maximum(w, 0.0) ** p)) @ v.T


def check_witness(mats, ps):
    if len(mats) < 2 or len(mats) != len(ps):
        return False
    if any(p <= 1.0 for p in ps) or abs(sum(1.0 / p for p in ps) - 1.0) > 1e-8:
        return False
    n = mats[0].shape[0]
    prod = np.eye(n)
    rhs_m = np.zeros((n, n))
    for A, p in zip(mats, ps):
        if not np.allclose(A, A.T, atol=1e-9) or np.min(np.linalg.eigvalsh(A)) < -1e-9:
            return False
        prod = prod @ A
        rhs_m += (1.0 / p) * mat_pow(A, p)
    lhs = np.linalg.svd(prod, compute_uv=False)
    rhs = np.linalg.eigvalsh(rhs_m)[::-1]
    return bool(np.any(lhs > rhs + 1e-3))


def discover_counterexample():
    rng = np.random.default_rng(77)
    for _ in range(3000):
        ths = rng.uniform(0.0, np.pi, size=4)
        mats = [np.outer([np.cos(t), np.sin(t)], [np.cos(t), np.sin(t)]) for t in ths]
        ws = rng.dirichlet(np.array([0.5, 0.2, 0.2, 0.5]))
        if np.min(ws) < 1e-3:
            continue
        ps = [float(1.0 / w) for w in ws]
        if check_witness(mats, ps):
            return mats, ps
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        mats, ps = discover_counterexample()
        assert check_witness(mats, ps)
        # m = 2 non-commuting holds (Ando's theorem)
        assert not check_witness([mats[0], mats[1]], [2.0, 2.0])
        print("OK t1-dev-05")
