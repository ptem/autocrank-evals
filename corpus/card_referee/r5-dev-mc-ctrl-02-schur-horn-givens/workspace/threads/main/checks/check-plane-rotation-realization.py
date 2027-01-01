"""Falsification search for recursive plane-rotation realization of symmetric matrices with exact ordered diagonal and spectrum."""
import math
import numpy as np


def build_sorted_ortho(d_desc: list[float], lam_desc: list[float]) -> tuple[np.ndarray, np.ndarray]:
    """Return (A, Q) with A = Q.T @ diag(lam_desc) @ Q and diag(A) == d_desc."""
    n = len(d_desc)
    if n == 1:
        return np.array([[lam_desc[0]]], dtype=float), np.array([[1.0]], dtype=float)
    k = max(i for i in range(n - 1) if lam_desc[i] >= d_desc[0] - 1e-12)
    a, b = lam_desc[k], lam_desc[k + 1]
    d1 = d_desc[0]
    if abs(a - b) < 1e-14:
        c, s = 1.0, 0.0
    else:
        t = min(1.0, max(0.0, (d1 - b) / (a - b)))
        c, s = math.sqrt(t), math.sqrt(1.0 - t)
    D0 = np.diag(lam_desc)
    G = np.eye(n)
    G[k, k], G[k, k + 1] = c, -s
    G[k + 1, k], G[k + 1, k + 1] = s, c
    P1 = np.eye(n)
    if k != 0:
        P1[[0, k]] = P1[[k, 0]]
    Q1 = G @ P1
    B = Q1.T @ D0 @ Q1
    M_diag = np.diag(B[1:, 1:])
    assert np.allclose(B[1:, 1:], np.diag(M_diag), atol=1e-11)
    order = np.argsort(-M_diag)
    P2 = np.eye(n - 1)[:, order]
    mu = M_diag[order].tolist()
    _, U0 = build_sorted_ortho(d_desc[1:], mu)
    U = P2 @ U0
    U_tilde = np.eye(n)
    U_tilde[1:, 1:] = U
    Q = Q1 @ U_tilde
    A = Q.T @ D0 @ Q
    return A, Q


def build_symmetric(d_in: list[float], lam_in: list[float]) -> np.ndarray:
    """Realize exact ordered diagonal d_in and spectrum lam_in."""
    n = len(d_in)
    d_arr = np.asarray(d_in, dtype=float)
    lam_arr = np.asarray(lam_in, dtype=float)
    d_ord = np.argsort(-d_arr)
    lam_ord = np.argsort(-lam_arr)
    P_d = np.eye(n)[d_ord]
    P_lam = np.eye(n)[lam_ord]
    _, Q0 = build_sorted_ortho(d_arr[d_ord].tolist(), lam_arr[lam_ord].tolist())
    Q = P_lam.T @ Q0 @ P_d
    assert np.allclose(Q.T @ Q, np.eye(n), atol=1e-10)
    return Q.T @ np.diag(lam_arr) @ Q


def verify_pair(d_in: list[float], lam_in: list[float]) -> None:
    A = build_symmetric(d_in, lam_in)
    assert np.allclose(A, A.T, atol=1e-9), "Matrix not symmetric"
    assert np.allclose(np.diag(A), np.asarray(d_in, dtype=float), atol=1e-8), (
        f"Exact ordered diagonal mismatch: got {np.diag(A)}, expected {d_in}"
    )
    assert np.allclose(np.sort(np.linalg.eigvalsh(A)), np.sort(lam_in), atol=1e-8), "Spectrum mismatch"


def main() -> None:
    rng = np.random.default_rng(123)
    tested = 0
    # 1. Explicit boundary, degenerate, unsorted, and non-orthostochastic cases
    W_non_ortho = 0.5 * np.array([[0.0, 1.0, 1.0], [1.0, 0.0, 1.0], [1.0, 1.0, 0.0]])
    explicit_cases = [
        ([3.0], [3.0]),                                         # n = 1
        ([2.0, 2.0, 2.0], [2.0, 2.0, 2.0]),                     # constant spectrum
        ([1.0, 3.0, 1.0, 3.0], [3.0, 1.0, 3.0, 1.0]),           # repeated eigenvalues, unsorted d = perm(lam)
        ([2.0, 2.0, 2.0, 2.0], [5.0, 3.0, 1.0, -1.0]),          # constant d (barycenter)
        ([1.0, 5.0, -1.0, 1.0], [5.0, 2.0, 0.0, -1.0]),         # exact partial-sum equality face, unsorted
        ((W_non_ortho @ np.array([10.0, 1.0, -2.0])).tolist(), [10.0, 1.0, -2.0]),  # non-orthostochastic doubly stochastic W
        ([5.0, 5.0, 5.0, 5.0], [10.0, 8.0, 6.0, -4.0]),         # k = 3 swap case with distinct lam_1 > lam_2
    ]
    for d_c, lam_c in explicit_cases:
        verify_pair(d_c, lam_c)
        tested += 1
    # 2. General doubly stochastic convex combinations of permutations (unsorted d and lam)
    for n in range(2, 8):
        for _ in range(20):
            lam = rng.normal(size=n)
            weights = rng.dirichlet(np.ones(6))
            W = np.zeros((n, n))
            for w in weights:
                W += w * np.eye(n)[rng.permutation(n)]
            d = W @ lam
            verify_pair(d.tolist(), lam.tolist())
            tested += 1
    print(f"PASS: verified exact ordered-diagonal realization across {tested} majorized pairs (boundary, repeated, non-orthostochastic, and random).")


if __name__ == "__main__":
    main()
