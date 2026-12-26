import numpy as np

rng = np.random.default_rng(2)
for n in (1, 2, 3, 5, 8):
    for _ in range(50):
        X = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
        Y = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
        lhs = np.linalg.norm(X @ Y - Y @ X, "fro") ** 2
        rhs = 2.0 * (np.linalg.norm(X, "fro") ** 2) * (np.linalg.norm(Y, "fro") ** 2)
        assert lhs <= rhs + 1e-9 * max(1.0, rhs)
    if n >= 2:
        # Sharp equality family
        X0 = np.zeros((n, n), dtype=complex)
        Y0 = np.zeros((n, n), dtype=complex)
        X0[0, 0], X0[1, 1] = 1.0, -1.0
        Y0[0, 1] = 1.0
        Q, _ = np.linalg.qr(rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n)))
        X, Y = Q @ X0 @ Q.conj().T, Q @ Y0 @ Q.conj().T
        lhs = np.linalg.norm(X @ Y - Y @ X, "fro") ** 2
        rhs = 2.0 * (np.linalg.norm(X, "fro") ** 2) * (np.linalg.norm(Y, "fro") ** 2)
        assert np.isclose(lhs, rhs, atol=1e-9)

print("PASS: commutator L2 bound and sharp 2x2-block equality cases verified.")
