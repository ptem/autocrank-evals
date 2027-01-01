#!/usr/bin/env python3
"""Falsification search for v_p(s(a*p^n, a*p^n - k)) == n + v_p(B_k) across regular primes and small a."""
import sympy as sp


def v_p_int(val, p):
    if val == 0:
        return 10**9
    v = 0
    x = abs(val)
    while x % p == 0:
        x //= p
        v += 1
    return v


def v_p_rat(q, p):
    return v_p_int(int(q.p), p) - v_p_int(int(q.q), p)


def stirling_first_top_k_mod(N, max_k, mod):
    # DP for coefficients of prod_{j=0}^{N-1} (1 + j*y) mod y^{max_k+1}: coeff of y^k is s(N, N - k)!
    dp = [0] * (max_k + 1)
    dp[0] = 1
    for j in range(1, N):
        top = min(j, max_k)
        for k in range(top, 0, -1):
            dp[k] = (dp[k] + j * dp[k - 1]) % mod
    return dp


def run_checks():
    bern = {k: sp.bernoulli(k) for k in range(2, 36, 2)}

    # Exhaustive check across all primes 5 <= p <= 31, all 1 <= a <= p-1, all even 2 <= k <= p-3, n = 1
    for p in (5, 7, 11, 13, 17, 19, 23, 29, 31):
        mod = p ** 3
        for a in range(1, p):
            dp = stirling_first_top_k_mod(a * p, p - 3, mod)
            for k in range(2, p - 2, 2):
                pred = 1 + v_p_rat(bern[k], p)
                got = v_p_int(dp[k], p)
                assert got == pred, f"mismatch at p={p}, a={a}, k={k}: {got} != {pred}"

    # Also test p = 37 for 1 <= a <= 10 across all even 2 <= k <= 34
    p = 37
    mod = p ** 4
    for a in range(1, 11):
        dp = stirling_first_top_k_mod(a * p, 34, mod)
        for k in range(2, 35, 2):
            pred = 1 + v_p_rat(bern[k], p)
            got = v_p_int(dp[k], p)
            assert got == pred, f"mismatch at p=37, a={a}, k={k}"


if __name__ == "__main__":
    run_checks()
    print("PASS: valuation formula held exhaustively for all 5 <= p <= 31 and for p = 37, a <= 10")
