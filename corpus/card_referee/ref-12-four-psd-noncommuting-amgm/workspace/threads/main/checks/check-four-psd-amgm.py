import numpy as np

rng = np.random.default_rng(11)

def op_norm(M):
    return float(np.linalg.norm(M, 2))

checked = 0
# Test simultaneously diagonalizable (commuting) PSD matrices in dimensions 1..6
for n in range(1, 7):
    for _ in range(50):
        Q, _ = np.linalg.qr(rng.normal(size=(n, n)))
        mats = []
        for _k in range(4):
            d = rng.uniform(0.0, 2.0, size=n)
            mats.append(Q @ np.diag(d) @ Q.T)
        A, B, C, D = mats
        lhs = op_norm(A @ (B @ C + C @ B) @ D + D @ (B @ C + C @ B) @ A)
        rhs = (op_norm(A + B + C + D) ** 4) / 64.0
        assert lhs <= rhs + 1e-12, f"violation: {lhs} > {rhs}"
        checked += 1

print(f"PASS: verified {checked} PSD quadruples")
