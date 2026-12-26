#!/usr/bin/env python3
"""Oracle for t1-f-07-psd-permutation-gram-top-eig."""
import itertools
import sys
import numpy as np
from scipy.optimize import minimize


def perm_gram_and_per(H):
    n = H.shape[0]
    perms = np.array(list(itertools.permutations(range(n))), dtype=int)
    Pi = np.ones((len(perms), len(perms)), dtype=np.complex128)
    for i in range(n):
        Pi *= H[perms[:, i][:, None], perms[:, i][None, :]]
    per_val = float(np.sum(Pi[0]).real)
    lmax = float(np.max(np.linalg.eigvalsh(Pi)))
    return lmax, per_val


def check_witness(H):
    if not np.allclose(H, H.conj().T, atol=1e-9):
        return False
    if np.min(np.linalg.eigvalsh(H)) < -1e-9:
        return False
    lmax, per_val = perm_gram_and_per(H)
    return lmax > per_val * (1.0 + 1e-3) + 1e-6


def discover_counterexample():
    perms5 = np.array(list(itertools.permutations(range(5))), dtype=int)
    bits5 = np.array(list(itertools.product((0, 1), repeat=5)), dtype=int)

    def unpack(v):
        X = np.empty((5, 2), dtype=np.complex128)
        X[0, 0] = 0.0
        X[0, 1] = 1.0
        X[1, 0] = np.cos(v[0])
        X[1, 1] = np.sin(v[0])
        for k in range(3):
            a = v[1 + k]
            th = v[4 + k]
            X[2 + k, 0] = np.cos(a)
            X[2 + k, 1] = np.sin(a) * np.exp(1j * th)
        return X

    def obj(v):
        X = unpack(v)
        Y = X[perms5[:, 0][:, None], bits5[:, 0][None, :]]
        for i in range(1, 5):
            Y = Y * X[perms5[:, i][:, None], bits5[:, i][None, :]]
        u = Y.sum(axis=0) / np.sqrt(120.0)
        per_val = float(np.vdot(u, u).real)
        G_perp = Y.conj().T @ Y - np.outer(u.conj(), u)
        lmax_perp = float(np.max(np.linalg.eigvalsh(G_perp)))
        return -lmax_perp / max(per_val, 1e-12)

    rng = np.random.default_rng(7)
    for _ in range(5):
        x0 = rng.uniform(0.1, np.pi - 0.1, size=7)
        x0[4:] = rng.uniform(0.0, 2.0 * np.pi, size=3)
        res = minimize(obj, x0, method="Nelder-Mead", options={"maxiter": 160})
        X = unpack(res.x)
        H = X @ X.conj().T
        if check_witness(H):
            return H
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        H = discover_counterexample()
        assert check_witness(H)
        # Entrywise nonnegative PSD matrix always obeys lambda_max = per(H)
        Xpos = np.array([[1.0, 2.0], [2.0, 1.0], [1.0, 1.0], [3.0, 1.0]])
        assert not check_witness(Xpos @ Xpos.T)
        print("OK t1-f-07", perm_gram_and_per(H))
