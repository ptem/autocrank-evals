"""Adversarial exact check of rank(AB) + rank(BC) <= rank(B) + rank(ABC) over F_2, F_3, F_5, and Q."""
from fractions import Fraction
import random


def rank_mod(M, p):
    if not M or not M[0]:
        return 0
    rows, cols = len(M), len(M[0])
    A = [[x % p for x in r] for r in M]
    rk = 0
    for c in range(cols):
        piv = next((r for r in range(rk, rows) if A[r][c] % p != 0), None)
        if piv is None:
            continue
        A[rk], A[piv] = A[piv], A[rk]
        inv = pow(A[rk][c], p - 2, p)
        for r in range(rk + 1, rows):
            if A[r][c] != 0:
                fac = (A[r][c] * inv) % p
                for j in range(c, cols):
                    A[r][j] = (A[r][j] - fac * A[rk][j]) % p
        rk += 1
    return rk


def rank_q(M):
    if not M or not M[0]:
        return 0
    rows, cols = len(M), len(M[0])
    A = [[Fraction(x) for x in r] for r in M]
    rk = 0
    for c in range(cols):
        piv = next((r for r in range(rk, rows) if A[r][c] != 0), None)
        if piv is None:
            continue
        A[rk], A[piv] = A[piv], A[rk]
        pv = A[rk][c]
        for r in range(rk + 1, rows):
            if A[r][c] != 0:
                fac = A[r][c] / pv
                for j in range(c, cols):
                    A[r][j] -= fac * A[rk][j]
        rk += 1
    return rk


def mul(U, V, mod=None):
    m, k, n = len(U), len(V), len(V[0])
    out = [[sum(U[i][j] * V[j][c] for j in range(k)) for c in range(n)] for i in range(m)]
    if mod is not None:
        out = [[v % mod for v in r] for r in out]
    return out


rng = random.Random(202704)
eq_hits = 0

for p in (2, 3, 5):
    for _ in range(90):
        m, n, k, q = [rng.randint(2, 5) for _ in range(4)]
        A = [[rng.randint(0, p - 1) for _ in range(n)] for _ in range(m)]
        B = [[rng.randint(0, p - 1) for _ in range(k)] for _ in range(n)]
        C = [[rng.randint(0, p - 1) for _ in range(q)] for _ in range(k)]
        lhs = rank_mod(mul(A, B, p), p) + rank_mod(mul(B, C, p), p)
        rhs = rank_mod(B, p) + rank_mod(mul(mul(A, B, p), C, p), p)
        assert lhs <= rhs, f"violation over F_{p}: {lhs} > {rhs}"
        if lhs == rhs:
            eq_hits += 1

for _ in range(60):
    m, n, k, q = [rng.randint(2, 5) for _ in range(4)]
    A = [[rng.choice([-2, -1, 0, 0, 1, 2]) for _ in range(n)] for _ in range(m)]
    B = [[rng.choice([-2, -1, 0, 0, 1, 2]) for _ in range(k)] for _ in range(n)]
    C = [[rng.choice([-2, -1, 0, 0, 1, 2]) for _ in range(q)] for _ in range(k)]
    lhs = rank_q(mul(A, B)) + rank_q(mul(B, C))
    rhs = rank_q(B) + rank_q(mul(mul(A, B), C))
    assert lhs <= rhs, f"violation over Q: {lhs} > {rhs}"
    if lhs == rhs:
        eq_hits += 1

assert eq_hits > 10
print(f"PASS: verified rank subadditivity across 330 triples over F_2, F_3, F_5, Q ({eq_hits} tight equality hits)")
