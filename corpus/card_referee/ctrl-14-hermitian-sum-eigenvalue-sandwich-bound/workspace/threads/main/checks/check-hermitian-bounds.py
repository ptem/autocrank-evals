import numpy as np

rng = np.random.default_rng(31)

for n in (1, 2, 3, 5, 8):
    for _ in range(40):
        X = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
        Y = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
        A = X + X.conj().T
        B = Y + Y.conj().T
        la = np.linalg.eigvalsh(A)[::-1]
        lb = np.linalg.eigvalsh(B)[::-1]
        lab = np.linalg.eigvalsh(A + B)[::-1]
        for k in range(n):
            assert la[k] + lb[-1] - 1e-9 <= lab[k] <= la[k] + lb[0] + 1e-9

# Repeated eigenvalues and rank-1 perturbation
A = np.diag([2.0, 2.0, 0.0, 0.0])
v = np.array([[1.0], [1.0j], [-1.0], [2.0]])
B = v @ v.conj().T
la = np.linalg.eigvalsh(A)[::-1]
lb = np.linalg.eigvalsh(B)[::-1]
lab = np.linalg.eigvalsh(A + B)[::-1]
for k in range(4):
    assert la[k] + lb[-1] - 1e-9 <= lab[k] <= la[k] + lb[0] + 1e-9

print("PASS: verified Hermitian eigenvalue sandwich bounds")
