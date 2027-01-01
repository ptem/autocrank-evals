"""Check equivalence of unique solvability of A X B + C X^* D = E with *-reciprocal-free spectrum of L(lambda)."""
import numpy as np


def rect_invertible(A, B, C, D) -> bool:
    n, m = A.shape
    dim = 2 * m * n
    cols = []
    for idx in range(dim):
        X = np.zeros((m, n), dtype=complex)
        r, c = divmod(idx // 2, n)
        X[r, c] = 1.0 if idx % 2 == 0 else 1.0j
        Y = A @ X @ B + C @ X.conj().T @ D
        cols.append(np.concatenate([Y.real.ravel(), Y.imag.ravel()]))
    return np.linalg.matrix_rank(np.column_stack(cols)) == dim


def pencil_star_recip_free_nonsing(A, B, C, D) -> bool:
    n, m = A.shape
    M = np.block([[np.zeros((n, n)), A], [B.conj().T, np.zeros((m, m))]])
    Nstar = np.block([[C, np.zeros((n, m))], [np.zeros((m, n)), D.conj().T]])
    eigs = np.linalg.eigvals(np.linalg.solve(Nstar, M))
    for l1 in eigs:
        for l2 in eigs:
            if abs(l1 * np.conj(l2) - 1.0) < 1e-7:
                return False
    return True


def main() -> None:
    rng = np.random.default_rng(42)
    tested = 0
    for n, m in [(1, 2), (2, 1), (2, 2), (2, 3), (3, 2)]:
        for _ in range(4):
            A = rng.normal(size=(n, m)) + 1j * rng.normal(size=(n, m))
            B = rng.normal(size=(n, m)) + 1j * rng.normal(size=(n, m))
            C = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n)) + 2.0 * np.eye(n)
            D = rng.normal(size=(m, m)) + 1j * rng.normal(size=(m, m)) + 2.0 * np.eye(m)
            assert rect_invertible(A, B, C, D) == pencil_star_recip_free_nonsing(A, B, C, D)
            # Also test boundary case where an eigenvalue of C^{-1} A D^{-*} B^* equals 1
            P = np.linalg.solve(C, A) @ np.linalg.solve(D.conj().T, B.conj().T)
            ev = np.linalg.eigvals(P)
            lam = ev[np.argmax(np.abs(ev))]
            A_crit = A / lam
            assert (not rect_invertible(A_crit, B, C, D)) and (not pencil_star_recip_free_nonsing(A_crit, B, C, D))
            tested += 2
    print(f"PASS: verified rectangular *-equation equivalence on {tested} nonsingular (C, D) pairs.")


if __name__ == "__main__":
    main()
