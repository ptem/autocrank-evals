import itertools
import numpy as np


def perm(M):
    n = M.shape[0]
    if n == 0:
        return 1.0 + 0j
    tot = 0.0 + 0j
    for p in itertools.permutations(range(n)):
        prod = 1.0 + 0j
        for i in range(n):
            prod *= M[i, p[i]]
        tot += prod
    return tot.real


def check_ineq(A):
    n = A.shape[0]
    B = A[1:, 1:]
    t1 = A[0, 0].real * perm(B)
    t2 = 0.0
    for k in range(1, n):
        idx = [i for i in range(1, n) if i != k]
        Bk = A[np.ix_(idx, idx)]
        t2 += (abs(A[0, k]) ** 2) * perm(Bk)
    lhs = t1 * t1 + t2 * t2
    rhs = perm(A) ** 2
    assert lhs <= rhs + 1e-6 * max(1.0, rhs)


rng = np.random.default_rng(7)
# Real symmetric PSD matrices for n = 2, 3, 4, 5
for n in (2, 3, 4, 5):
    for _ in range(30):
        X = rng.normal(size=(n, n))
        check_ineq(X @ X.T)

# Complex Hermitian PSD matrices for n = 2, 3
for n in (2, 3):
    for _ in range(40):
        X = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
        check_ineq(X @ X.conj().T)

print("PASS: all real PSD (n <= 5) and complex PSD (n <= 3) permanent expansion tests passed.")
