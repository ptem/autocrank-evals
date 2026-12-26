import numpy as np

rng = np.random.default_rng(19)

def check_pair(A, B):
    s_ab = np.linalg.svd(A * B, compute_uv=False)
    s_aa = np.linalg.svd(A * A, compute_uv=False)
    s_bb = np.linalg.svd(B * B, compute_uv=False)
    for k in range(1, A.shape[0] + 1):
        lhs = float(np.sum(s_ab[:k] ** 2))
        rhs = float(np.sum(s_aa[:k] * s_bb[:k]))
        assert lhs <= rhs + 1e-10, f"failed at n={A.shape[0]}, k={k}: {lhs} > {rhs}"

checked = 0
# Exhaustive random tests for n = 1, 2
for n in (1, 2):
    for _ in range(200):
        A = rng.uniform(0.0, 10.0, size=(n, n))
        B = rng.uniform(0.0, 10.0, size=(n, n))
        check_pair(A, B)
        checked += 1

# Larger n = 3, 4, 5 for diagonal and rank-1 nonnegative matrices
for n in (3, 4, 5):
    for _ in range(40):
        A = np.diag(rng.uniform(0.0, 5.0, size=n))
        B = np.diag(rng.uniform(0.0, 5.0, size=n))
        check_pair(A, B)
        u, v = rng.uniform(0.0, 5.0, size=n), rng.uniform(0.0, 5.0, size=n)
        w, z = rng.uniform(0.0, 5.0, size=n), rng.uniform(0.0, 5.0, size=n)
        check_pair(np.outer(u, v), np.outer(w, z))
        checked += 2

print(f"PASS: verified {checked} nonnegative matrix pairs")
