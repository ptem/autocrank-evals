import numpy as np

rng = np.random.default_rng(4)
for n in (2, 3, 5, 8):
    for k in (1, 2, 3, 5, 7):
        for _ in range(30):
            M = np.abs(rng.normal(size=(n, n)))
            A = 0.5 * (M + M.T)
            u = np.abs(rng.normal(size=n))
            u /= np.linalg.norm(u)
            Ak = np.linalg.matrix_power(A, k)
            lhs = float(u @ Ak @ u)
            rhs = float(u @ A @ u) ** k
            assert lhs >= rhs * (1.0 - 1e-9) - 1e-12
    # Sharp equality case: adjacency matrix of cycle C_n with uniform unit vector
    if n >= 3:
        A = np.zeros((n, n))
        for i in range(n):
            A[i, (i + 1) % n] = A[(i + 1) % n, i] = 1.0
        u = np.ones(n) / np.sqrt(n)
        for k in (3, 5):
            lhs = float(u @ np.linalg.matrix_power(A, k) @ u)
            rhs = float(u @ A @ u) ** k
            assert np.isclose(lhs, rhs, rtol=1e-9, atol=1e-12)

print("PASS: nonnegative symmetric power quadratic bound and regular-graph equality verified.")
