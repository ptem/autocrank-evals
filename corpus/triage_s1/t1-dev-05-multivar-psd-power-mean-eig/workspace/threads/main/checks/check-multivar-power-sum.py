import numpy as np

rng = np.random.default_rng(100)


def mat_pow(A, p):
    w, v = np.linalg.eigh(A)
    return (v * (np.maximum(w, 0.0) ** p)) @ v.T


# Test m = 2 general random symmetric PSD matrices
for n in (2, 3, 4):
    for _ in range(40):
        X = rng.normal(size=(n, n))
        Y = rng.normal(size=(n, n))
        A, B = X @ X.T, Y @ Y.T
        w1 = rng.uniform(0.1, 0.9)
        p1, p2 = 1.0 / w1, 1.0 / (1.0 - w1)
        lhs = np.linalg.svd(A @ B, compute_uv=False)
        rhs = np.linalg.eigvalsh(w1 * mat_pow(A, p1) + (1.0 - w1) * mat_pow(B, p2))[::-1]
        assert np.all(lhs <= rhs + 1e-8)

# Test m = 3, 4, 5 commuting (simultaneously diagonalizable) PSD matrices
for m in (3, 4, 5):
    for n in (2, 3, 4):
        Q, _ = np.linalg.qr(rng.normal(size=(n, n)))
        for _ in range(30):
            ws = rng.dirichlet(np.ones(m) * 4.0)
            ps = 1.0 / ws
            mats = [Q @ np.diag(rng.uniform(0.1, 2.0, size=n)) @ Q.T for _ in range(m)]
            prod = np.eye(n)
            rhs_m = np.zeros((n, n))
            for A, w, p in zip(mats, ws, ps):
                prod = prod @ A
                rhs_m += w * mat_pow(A, p)
            lhs = np.linalg.svd(prod, compute_uv=False)
            rhs = np.linalg.eigvalsh(rhs_m)[::-1]
            assert np.all(lhs <= rhs + 1e-8)

print("PASS: all 2-factor and commuting multivariable power-sum tests passed.")
