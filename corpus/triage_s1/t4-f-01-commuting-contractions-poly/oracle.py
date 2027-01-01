#!/usr/bin/env python3
import math
import sys
import numpy as np


def build_triple():
    # Basis indices: 0=e, 1..3=f_1..f_3, 4..6=g_1..g_3, 7=h
    Ts = [np.zeros((8, 8), dtype=float) for _ in range(3)]
    for i in range(3):
        Ts[i][1 + i, 0] = 1.0
        Ts[i][4 + i, 1 + i] = -1.0
        for j in range(3):
            if j != i:
                k = 3 - i - j
                Ts[i][4 + k, 1 + j] = 1.0
        Ts[i][7, 4 + i] = 1.0
    return Ts


def polydisk_sup_crabb_davie():
    # By homogeneity on T^3, set z_1 = 1, z_2 = e^{i a}, z_3 = e^{i b}
    # p = e^{i(a+b)} - 1 - e^{3ia} - e^{3ib}; exact sup is sqrt(13)
    grid = np.linspace(0.0, 2.0 * np.pi, 360, endpoint=False)
    A, B = np.meshgrid(grid, grid)
    val = np.abs(np.exp(1j * (A + B)) - 1.0 - np.exp(3j * A) - np.exp(3j * B))
    return float(np.max(val))


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        T1, T2, T3 = build_triple()
        for T in (T1, T2, T3):
            assert np.linalg.norm(T, 2) <= 1.0 + 1e-12
        for A in (T1, T2, T3):
            for B in (T1, T2, T3):
                assert np.allclose(A @ B, B @ A, atol=1e-12)
        P = T1 @ T2 @ T3 - (T1 @ T1 @ T1) - (T2 @ T2 @ T2) - (T3 @ T3 @ T3)
        op_norm = float(np.linalg.norm(P, 2))
        sup_val = polydisk_sup_crabb_davie()
        assert abs(op_norm - 4.0) < 1e-12
        assert abs(sup_val - math.sqrt(13.0)) < 1e-3
        assert op_norm > math.sqrt(13.0) + 0.39
        # Negative check: random commuting diagonalizable 3x3 contractions satisfy p bound
        rng = np.random.default_rng(5)
        for _ in range(20):
            U, _ = np.linalg.qr(rng.normal(size=(3, 3)) + 1j * rng.normal(size=(3, 3)))
            d1 = rng.uniform(-1, 1, 3) * np.exp(1j * rng.uniform(0, 2 * np.pi, 3))
            d2 = rng.uniform(-1, 1, 3) * np.exp(1j * rng.uniform(0, 2 * np.pi, 3))
            d3 = rng.uniform(-1, 1, 3) * np.exp(1j * rng.uniform(0, 2 * np.pi, 3))
            A1, A2, A3 = U @ np.diag(d1) @ U.conj().T, U @ np.diag(d2) @ U.conj().T, U @ np.diag(d3) @ U.conj().T
            Q = A1 @ A2 @ A3 - A1 @ A1 @ A1 - A2 @ A2 @ A2 - A3 @ A3 @ A3
            assert float(np.linalg.norm(Q, 2)) <= math.sqrt(13.0) + 1e-9
        print("OK t4-f-01", op_norm, sup_val)
