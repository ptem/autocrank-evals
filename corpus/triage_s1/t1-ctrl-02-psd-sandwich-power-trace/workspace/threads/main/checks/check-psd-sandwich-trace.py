import numpy as np


def mpow(H, p):
    w, v = np.linalg.eigh(0.5 * (H + H.conj().T))
    return (v * (np.maximum(w, 0.0) ** p)) @ v.conj().T


rng = np.random.default_rng(3)
for n in (2, 3, 5):
    for q, r in ((1.0, 1.5), (1.3, 0.7), (2.0, 1.0), (2.5, 0.4)):
        for _ in range(20):
            X = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
            Y = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
            A, B = X @ X.conj().T, Y @ Y.conj().T
            lhs = np.trace(mpow(B @ A @ B, q * r)).real
            rhs = np.trace(mpow(mpow(B, q) @ mpow(A, q) @ mpow(B, q), r)).real
            assert lhs <= rhs * (1.0 + 1e-8) + 1e-9
    # Commuting equality case
    Q, _ = np.linalg.qr(rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n)))
    A = Q @ np.diag(rng.uniform(0.0, 3.0, size=n)) @ Q.conj().T
    B = Q @ np.diag(rng.uniform(0.0, 3.0, size=n)) @ Q.conj().T
    lhs = np.trace(mpow(B @ A @ B, 1.7 * 0.8)).real
    rhs = np.trace(mpow(mpow(B, 1.7) @ mpow(A, 1.7) @ mpow(B, 1.7), 0.8)).real
    assert np.isclose(lhs, rhs, rtol=1e-8, atol=1e-9)

print("PASS: PSD sandwich power trace inequality and commuting equality cases verified.")
