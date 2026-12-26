#!/usr/bin/env python3
"""Oracle for t1-dev-02-doubly-stochastic-l2-contraction."""
import sys
import numpy as np


def uniform_rhs(K):
    n = K.shape[0]
    P = np.eye(n) - np.ones((n, n)) / n
    M = P @ (K.T @ K) @ P
    return float(np.max(np.linalg.eigvalsh(M)))


def ratio_at(K, p, v):
    Kp = K @ p
    Kv = K @ v
    num = float(np.sum((Kv ** 2) / Kp))
    den = float(np.sum((v ** 2) / p))
    return num / den


def check_witness(K, p, v):
    n = K.shape[0]
    if n < 2 or np.any(K < -1e-12):
        return False
    if not (np.allclose(K.sum(axis=0), 1.0, atol=1e-9) and np.allclose(K.sum(axis=1), 1.0, atol=1e-9)):
        return False
    if np.any(p <= 0) or not np.isclose(np.sum(p), 1.0, atol=1e-9):
        return False
    if abs(np.sum(v)) > 1e-9 or np.linalg.norm(v) <= 1e-9:
        return False
    return ratio_at(K, p, v) > uniform_rhs(K) + 1e-3


def discover_counterexample():
    rng = np.random.default_rng(7)
    perms = [
        np.array([[1,0,0],[0,1,0],[0,0,1]], float),
        np.array([[0,1,0],[1,0,0],[0,0,1]], float),
        np.array([[1,0,0],[0,0,1],[0,1,0]], float),
        np.array([[0,0,1],[0,1,0],[1,0,0]], float),
        np.array([[0,1,0],[0,0,1],[1,0,0]], float),
        np.array([[0,0,1],[1,0,0],[0,1,0]], float),
    ]
    for _ in range(2000):
        w = rng.dirichlet(np.ones(6) * 0.4)
        K = sum(wi * Pi for wi, Pi in zip(w, perms))
        p = rng.dirichlet(np.ones(3) * 0.3)
        if np.min(p) < 1e-4 or np.min(K @ p) < 1e-4:
            continue
        v = rng.normal(size=3)
        v -= v.mean()
        if check_witness(K, p, v):
            return K, p, v
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        K, p, v = discover_counterexample()
        assert check_witness(K, p, v)
        # n = 2 doubly stochastic holds
        K2 = np.array([[0.3, 0.7], [0.7, 0.3]])
        assert not check_witness(K2, np.array([0.1, 0.9]), np.array([1.0, -1.0]))
        print("OK t1-dev-02", ratio_at(K, p, v), uniform_rhs(K))
