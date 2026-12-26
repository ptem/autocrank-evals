import numpy as np

rng = np.random.default_rng(1)
for n in (1, 2, 3, 5, 7):
    for _ in range(40):
        A = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
        B = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
        lhs = 2.0 * np.linalg.svd(A @ B.conj().T, compute_uv=False)
        rhs = np.linalg.svd(A.conj().T @ A + B.conj().T @ B, compute_uv=False)
        assert np.all(lhs <= rhs + 1e-9)
    # Sharp boundary equality test: B = U A for random unitary U
    Q, _ = np.linalg.qr(rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n)))
    A = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
    B = Q @ A
    lhs = 2.0 * np.linalg.svd(A @ B.conj().T, compute_uv=False)
    rhs = np.linalg.svd(A.conj().T @ A + B.conj().T @ B, compute_uv=False)
    assert np.allclose(lhs, rhs, atol=1e-9)

print("PASS: singular-value product-Gram bound and unitary equality cases verified.")
