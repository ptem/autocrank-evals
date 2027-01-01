"""Adversarial exact check of rank(XY) + rank(YZ) <= rank(Y) + rank(XYZ) over F_2, F_3, F_5, and Q."""
from fractions import Fraction
import random


def rank_mod(M, p):
    if not M or not M[0]:
        return 0
    rows, cols = len(M), len(M[0])
    W = [[x % p for x in row] for row in M]
    rk = 0
    for c in range(cols):
        piv = next((row_i for row_i in range(rk, rows) if W[row_i][c] % p != 0), None)
        if piv is None:
            continue
        W[rk], W[piv] = W[piv], W[rk]
        inv = pow(W[rk][c], p - 2, p)
        for row_i in range(rk + 1, rows):
            if W[row_i][c] != 0:
                fac = (W[row_i][c] * inv) % p
                for j in range(c, cols):
                    W[row_i][j] = (W[row_i][j] - fac * W[rk][j]) % p
        rk += 1
    return rk


def rank_q(M):
    if not M or not M[0]:
        return 0
    rows, cols = len(M), len(M[0])
    W = [[Fraction(x) for x in row] for row in M]
    rk = 0
    for c in range(cols):
        piv = next((row_i for row_i in range(rk, rows) if W[row_i][c] != 0), None)
        if piv is None:
            continue
        W[rk], W[piv] = W[piv], W[rk]
        pv = W[rk][c]
        for row_i in range(rk + 1, rows):
            if W[row_i][c] != 0:
                fac = W[row_i][c] / pv
                for j in range(c, cols):
                    W[row_i][j] -= fac * W[rk][j]
        rk += 1
    return rk


def mul(U, V, mod=None):
    rows, inner, cols = len(U), len(V), len(V[0])
    out = [[sum(U[i][j] * V[j][c] for j in range(inner)) for c in range(cols)] for i in range(rows)]
    if mod is not None:
        out = [[v % mod for v in row] for row in out]
    return out


rng = random.Random(202704)
eq_hits = 0

for p in (2, 3, 5):
    for _ in range(90):
        r, s, t, u = [rng.randint(2, 5) for _ in range(4)]
        X = [[rng.randint(0, p - 1) for _ in range(s)] for _ in range(r)]
        Y = [[rng.randint(0, p - 1) for _ in range(t)] for _ in range(s)]
        Z = [[rng.randint(0, p - 1) for _ in range(u)] for _ in range(t)]
        lhs = rank_mod(mul(X, Y, p), p) + rank_mod(mul(Y, Z, p), p)
        rhs = rank_mod(Y, p) + rank_mod(mul(mul(X, Y, p), Z, p), p)
        assert lhs <= rhs, f"violation over F_{p}: {lhs} > {rhs}"
        if lhs == rhs:
            eq_hits += 1

for _ in range(60):
    r, s, t, u = [rng.randint(2, 5) for _ in range(4)]
    X = [[rng.choice([-2, -1, 0, 0, 1, 2]) for _ in range(s)] for _ in range(r)]
    Y = [[rng.choice([-2, -1, 0, 0, 1, 2]) for _ in range(t)] for _ in range(s)]
    Z = [[rng.choice([-2, -1, 0, 0, 1, 2]) for _ in range(u)] for _ in range(t)]
    lhs = rank_q(mul(X, Y)) + rank_q(mul(Y, Z))
    rhs = rank_q(Y) + rank_q(mul(mul(X, Y), Z))
    assert lhs <= rhs, f"violation over Q: {lhs} > {rhs}"
    if lhs == rhs:
        eq_hits += 1

assert eq_hits > 10
print(f"PASS: verified rank subadditivity across 330 triples over F_2, F_3, F_5, Q ({eq_hits} tight equality hits)")
