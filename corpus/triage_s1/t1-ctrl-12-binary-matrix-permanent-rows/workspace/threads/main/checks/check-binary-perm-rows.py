import math
import numpy as np


def perm_exact(A):
    n = A.shape[0]
    tot = 0
    for mask in range(1, 1 << n):
        cols = [j for j in range(n) if (mask >> j) & 1]
        prod = 1
        for i in range(n):
            prod *= int(sum(A[i, j] for j in cols))
        if (n - len(cols)) % 2 == 1:
            tot -= prod
        else:
            tot += prod
    return tot


rng = np.random.default_rng(5)
for n in (2, 4, 6, 8):
    for _ in range(30):
        A = (rng.random((n, n)) < rng.uniform(0.25, 0.85)).astype(int)
        for i in range(n):
            if A[i].sum() == 0:
                A[i, rng.integers(n)] = 1
        r = A.sum(axis=1)
        lhs = perm_exact(A)
        rhs = math.prod(math.factorial(int(ri)) ** (1.0 / int(ri)) for ri in r)
        assert lhs <= rhs * (1.0 + 1e-9) + 1e-12
    # Sharp equality case: block diagonal J_d1 + J_d2
    A = np.zeros((n, n), dtype=int)
    h = n // 2
    A[:h, :h] = 1
    A[h:, h:] = 1
    r = A.sum(axis=1)
    lhs = perm_exact(A)
    rhs = math.prod(math.factorial(int(ri)) ** (1.0 / int(ri)) for ri in r)
    assert math.isclose(lhs, rhs, rel_tol=1e-9)

print("PASS: binary matrix permanent row-sum bound and block-clique equality verified.")
