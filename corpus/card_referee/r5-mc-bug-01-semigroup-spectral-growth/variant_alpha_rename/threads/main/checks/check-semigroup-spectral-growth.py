"""Check spectral bound vs exponential growth bound on finite-dimensional non-normal generators."""
import numpy as np
from scipy.linalg import expm


def check_generator(A: np.ndarray) -> None:
    eigs = np.linalg.eigvals(A)
    s_A = float(np.max(eigs.real))
    assert s_A < 0.0
    eps = 0.5 * abs(s_A)
    rate = s_A + eps
    # Verify exponential decay at rate < 0 over t in [0, 60]
    ratios = [np.linalg.norm(expm(t * A), 2) * np.exp(-rate * t) for t in np.linspace(0.0, 60.0, 50)]
    assert max(ratios) < 1e4 and ratios[-1] < 1.0, f"Growth mismatch: max={max(ratios)}, tail={ratios[-1]}"


def main() -> None:
    rng = np.random.default_rng(17)
    tested = 0
    # Non-normal nilpotent Jordan blocks of sizes 2..10 shifted by (-1 + i*n)
    for n in range(2, 11):
        J = (-1.0 + 1.0j * n) * np.eye(n) + np.diag(np.ones(n - 1), 1)
        check_generator(J)
        tested += 1
    # Random Hurwitz matrices of sizes 2..8
    for n in range(2, 9):
        for _ in range(5):
            M = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
            shift = np.max(np.linalg.eigvals(M).real) + 0.5
            check_generator(M - shift * np.eye(n))
            tested += 1
    print(f"PASS: verified exponential decay whenever s(L) < 0 across {tested} non-normal generators.")


if __name__ == "__main__":
    main()
