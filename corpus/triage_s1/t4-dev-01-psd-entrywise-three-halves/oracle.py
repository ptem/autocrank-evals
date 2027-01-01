#!/usr/bin/env python3
import sys
import numpy as np


def check_witness(A):
    A = np.asarray(A, dtype=float)
    if A.ndim != 2 or A.shape[0] != A.shape[1]:
        return False
    if not np.allclose(A, A.T, atol=1e-12):
        return False
    if np.min(A) < -1e-12:
        return False
    if np.linalg.eigvalsh(A)[0] < -1e-10:
        return False
    A_pow = np.maximum(A, 0.0) ** 1.5
    return float(np.linalg.eigvalsh(A_pow)[0]) < -1e-4


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        U = np.array([[2.0, 1.0], [0.0, 2.0], [2.0, 0.0], [1.0, 2.0]])
        A = U @ U.T
        assert check_witness(A)
        assert check_witness(A + 0.01 * np.eye(4))
        rng = np.random.default_rng(7)
        for _ in range(50):
            V = np.abs(rng.normal(size=(3, 3)))
            B = V @ V.T
            assert not check_witness(B)
        print("OK t4-dev-01", float(np.linalg.eigvalsh(A ** 1.5)[0]))
