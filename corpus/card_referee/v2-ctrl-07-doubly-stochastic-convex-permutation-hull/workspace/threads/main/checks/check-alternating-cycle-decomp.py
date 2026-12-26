import numpy as np

EPS = 1e-11

def frac_count(A):
    return int(np.sum((A > EPS) & (A < 1.0 - EPS)))

def is_doubly_stochastic(A):
    return (
        np.all(A >= -1e-10)
        and np.allclose(A.sum(axis=1), 1.0, atol=1e-9)
        and np.allclose(A.sum(axis=0), 1.0, atol=1e-9)
    )

def find_even_cycle(A):
    n = A.shape[0]
    adj = {i: [] for i in range(2 * n)}
    for i in range(n):
        for j in range(n):
            if EPS < A[i, j] < 1.0 - EPS:
                adj[i].append(n + j)
                adj[n + j].append(i)
    start = next(v for v in range(2 * n) if len(adj[v]) > 0)
    walk = [start]
    pos = {start: 0}
    while True:
        u = walk[-1]
        prev = walk[-2] if len(walk) >= 2 else -1
        assert len(adj[u]) >= 2
        nxt = next(w for w in adj[u] if w != prev)
        if nxt in pos:
            cyc = walk[pos[nxt]:] + [nxt]
            assert len(cyc) - 1 >= 4 and (len(cyc) - 1) % 2 == 0
            return cyc
        pos[nxt] = len(walk)
        walk.append(nxt)

def cycle_split(A):
    m = frac_count(A)
    cyc = find_even_cycle(A)
    n = A.shape[0]
    D = np.zeros((n, n))
    m_plus, m_minus = [], []
    for t in range(len(cyc) - 1):
        u, v = cyc[t], cyc[t + 1]
        r, c = (u, v - n) if u < n else (v, u - n)
        if t % 2 == 0:
            D[r, c] = 1.0
            m_plus.append((r, c))
        else:
            D[r, c] = -1.0
            m_minus.append((r, c))
    alpha = min(A[r, c] for r, c in m_minus)
    beta = min(A[r, c] for r, c in m_plus)
    B = np.clip(A + alpha * D, 0.0, 1.0)
    C = np.clip(A - beta * D, 0.0, 1.0)
    assert is_doubly_stochastic(B) and is_doubly_stochastic(C)
    assert frac_count(B) < m and frac_count(C) < m
    theta = beta / (alpha + beta)
    assert 0.0 < theta < 1.0
    assert np.allclose(theta * B + (1.0 - theta) * C, A, atol=1e-10)
    return theta, B, C

def decompose_full(A):
    if frac_count(A) == 0:
        P = np.round(A)
        assert np.all((P == 0) | (P == 1)) and is_doubly_stochastic(P)
        return [(1.0, P)]
    theta, B, C = cycle_split(A)
    res_B = decompose_full(B)
    res_C = decompose_full(C)
    return [(theta * w, P) for w, P in res_B] + [((1.0 - theta) * w, P) for w, P in res_C]

def verify_full(A):
    assert is_doubly_stochastic(A)
    terms = decompose_full(A)
    assert abs(sum(w for w, _ in terms) - 1.0) < 1e-10
    assert all(w > -1e-12 for w, _ in terms)
    recon = sum(w * P for w, P in terms)
    assert np.allclose(recon, A, atol=1e-9)

def verify_descent(A):
    assert is_doubly_stochastic(A)
    cur = A.copy()
    while frac_count(cur) > 0:
        _, B, C = cycle_split(cur)
        cur = B if frac_count(B) <= frac_count(C) else C
    P = np.round(cur)
    assert np.all((P == 0) | (P == 1)) and is_doubly_stochastic(P)

# 1) n = 1 boundary case
verify_full(np.array([[1.0]]))

# 2) Full convex reconstruction on dense asymmetric n = 3
rng = np.random.default_rng(123)
for _ in range(3):
    weights = rng.dirichlet(np.ones(5))
    A = np.zeros((3, 3))
    for w in weights:
        P = np.zeros((3, 3))
        P[np.arange(3), rng.permutation(3)] = 1.0
        A += w * P
    verify_full(A)

# 3) Full convex reconstruction on Sinkhorn-scaled sparse asymmetric 4x4 matrix
S = np.array([[2.0, 1.0, 0.0, 0.0],
              [0.0, 3.0, 1.0, 2.0],
              [1.0, 0.0, 4.0, 1.0],
              [1.0, 2.0, 0.0, 3.0]])
for _ in range(80):
    S /= S.sum(axis=1, keepdims=True)
    S /= S.sum(axis=0, keepdims=True)
verify_full(S)

# 4) Step-invariant descent on dense asymmetric n = 5 and n = 8
for n in (5, 8):
    weights = rng.dirichlet(np.ones(n + 2))
    A = np.zeros((n, n))
    for w in weights:
        P = np.zeros((n, n))
        P[np.arange(n), rng.permutation(n)] = 1.0
        A += w * P
    verify_descent(A)

print("PASS: verified alternating-cycle decomposition on n=1,3,4 (full) and n=5,8 (step-descent)")
