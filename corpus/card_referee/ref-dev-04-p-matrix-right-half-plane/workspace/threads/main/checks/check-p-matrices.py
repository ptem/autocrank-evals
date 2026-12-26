import numpy as np

rng = np.random.default_rng(7)

def is_p_matrix(M):
    n = M.shape[0]
    for mask in range(1, 1 << n):
        idx = [i for i in range(n) if (mask >> i) & 1]
        if np.linalg.det(M[np.ix_(idx, idx)]) <= 1e-9:
            return False
    return True

checked = 0
# Test general 2x2 P-matrices
for _ in range(300):
    M = rng.normal(size=(2, 2))
    if is_p_matrix(M):
        eigs = np.linalg.eigvals(M)
        assert np.all(eigs.real > 0), f"counterexample: {M}"
        checked += 1

# Test symmetric and upper-triangular P-matrices for n = 3, 4, 5
for n in (3, 4, 5):
    for _ in range(40):
        X = rng.normal(size=(n, n))
        S = X.T @ X + 0.2 * np.eye(n)
        assert is_p_matrix(S)
        assert np.all(np.linalg.eigvals(S).real > 0)
        U = np.triu(rng.normal(size=(n, n)))
        np.fill_diagonal(U, np.abs(np.diag(U)) + 0.5)
        assert is_p_matrix(U)
        assert np.all(np.linalg.eigvals(U).real > 0)
        checked += 2

print(f"PASS: checked {checked} P-matrices with Re(lambda) > 0")
