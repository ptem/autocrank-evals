#!/usr/bin/env python3
"""Falsification search comparing skew vs symmetric Frobenius operator norms of X -> AX + XA^T."""
import math
import numpy as np


def sym_skew_bases(n):
    sym_cols = []
    skew_cols = []
    for i in range(n):
        e = np.zeros((n, n), dtype=float)
        e[i, i] = 1.0
        sym_cols.append(e.ravel())
        for j in range(i + 1, n):
            s = np.zeros((n, n), dtype=float)
            s[i, j] = s[j, i] = 1.0 / math.sqrt(2.0)
            sym_cols.append(s.ravel())
            k = np.zeros((n, n), dtype=float)
            k[i, j] = 1.0 / math.sqrt(2.0)
            k[j, i] = -1.0 / math.sqrt(2.0)
            skew_cols.append(k.ravel())
    return np.column_stack(sym_cols), np.column_stack(skew_cols)


def op_norms(A, Q_sym, Q_skew):
    n = A.shape[0]
    I = np.eye(n)
    L = np.kron(I, A) + np.kron(A, I)
    n_sym = float(np.linalg.norm(Q_sym.T @ L @ Q_sym, 2))
    n_skew = float(np.linalg.norm(Q_skew.T @ L @ Q_skew, 2))
    return n_sym, n_skew


def run_checks():
    rng = np.random.default_rng(2026)
    for n in [2, 3, 4, 5, 6]:
        Qs, Qk = sym_skew_bases(n)
        for _ in range(30):
            A = rng.normal(size=(n, n))
            n_sym, n_skew = op_norms(A, Qs, Qk)
            assert n_skew <= n_sym + 1e-10

    # Normal, symmetric, and skew-symmetric matrices in n = 7, 8
    for n in [7, 8]:
        Qs, Qk = sym_skew_bases(n)
        for _ in range(20):
            Q, _ = np.linalg.qr(rng.normal(size=(n, n)))
            # Real normal block-diagonal with 2x2 rotation blocks
            B = np.zeros((n, n))
            idx = 0
            while idx + 1 < n:
                a, b = rng.normal(size=2)
                B[idx : idx + 2, idx : idx + 2] = [[a, b], [-b, a]]
                idx += 2
            if idx < n:
                B[idx, idx] = rng.normal()
            A = Q @ B @ Q.T
            n_sym, n_skew = op_norms(A, Qs, Qk)
            assert n_skew <= n_sym + 1e-10


if __name__ == "__main__":
    run_checks()
    print("PASS: symmetric norm dominated skew norm on all n<=6 random and n=7,8 normal matrices")
