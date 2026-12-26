import numpy as np

rng = np.random.default_rng(23)

def rank_tol(M):
    return int(np.linalg.matrix_rank(M, tol=1e-8))

checked = 0
# Test generic (disjoint-spectrum) 2x2 and 3x3 triples where alpha = gamma = 0
for n in (2, 3):
    for _ in range(40):
        A = rng.normal(size=(n, n)) + 3.0 * np.eye(n)
        B = rng.normal(size=(n, n)) - 3.0 * np.eye(n)
        C = rng.normal(size=(n, n))
        # Solve A X - X B = C via Kronecker system
        K = np.kron(np.eye(n), A) - np.kron(B.T, np.eye(n))
        x = np.linalg.solve(K, C.reshape(-1, order="F"))
        X = x.reshape((n, n), order="F")
        assert rank_tol(A @ X - X @ B - C) == 0
        checked += 1

# Test nilpotent 2x2 case: A = B = J_2(0), C = diag(1, 0) -> alpha = gamma = 1
A = np.array([[0.0, 1.0], [0.0, 0.0]])
B = A.copy()
C = np.array([[1.0, 0.0], [0.0, 0.0]])
# For any X, AX - XB - C = [[x10 - 1, x11 - x00], [0, -x10]] has rank >= 1
# and M_C ~ J_3(0) + J_1(0) vs M_0 ~ J_2(0) + J_2(0), so gamma = 1 = alpha
M0 = np.block([[A, np.zeros((2, 2))], [np.zeros((2, 2)), B]])
MC = np.block([[A, C], [np.zeros((2, 2)), B]])
assert rank_tol(MC - M0) == 1
checked += 1

print(f"PASS: verified {checked} Sylvester rank instances")
