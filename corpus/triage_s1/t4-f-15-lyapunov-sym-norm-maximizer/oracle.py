#!/usr/bin/env python3
import math
import sys
import numpy as np


def sym_skew_norms(A):
    n = A.shape[0]
    sym_cols, skew_cols = [], []
    for i in range(n):
        e = np.zeros((n, n))
        e[i, i] = 1.0
        sym_cols.append(e.ravel())
        for j in range(i + 1, n):
            s = np.zeros((n, n))
            s[i, j] = s[j, i] = 1.0 / math.sqrt(2.0)
            sym_cols.append(s.ravel())
            k = np.zeros((n, n))
            k[i, j] = 1.0 / math.sqrt(2.0)
            k[j, i] = -1.0 / math.sqrt(2.0)
            skew_cols.append(k.ravel())
    Qs = np.column_stack(sym_cols)
    Qk = np.column_stack(skew_cols)
    I = np.eye(n)
    L = np.kron(I, A) + np.kron(A, I)
    return float(np.linalg.norm(Qs.T @ L @ Qs, 2)), float(np.linalg.norm(Qk.T @ L @ Qk, 2))


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A = np.array([
            [-5, -1, 11, -8, 4, 0, -4],
            [0, -4, 10, -5, -13, -15, -1],
            [-6, 7, -4, 1, 5, -15, 2],
            [-13, 10, 0, -4, 2, -8, 0],
            [-13, 0, -5, 11, -12, 0, -1],
            [11, 4, -2, 5, 0, -10, 1],
            [-4, -14, 1, 6, 13, -6, 5],
        ], dtype=float)
        n_sym, n_skew = sym_skew_norms(A)
        assert n_skew > n_sym + 0.22
        # Negative check: random 6x6 matrix satisfies n_skew <= n_sym
        rng = np.random.default_rng(11)
        s6, k6 = sym_skew_norms(rng.normal(size=(6, 6)))
        assert k6 <= s6 + 1e-10
        print("OK t4-f-15", n_skew, n_sym, n_skew / n_sym)
