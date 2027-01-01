#!/usr/bin/env python3
import sys
import sympy as sp


def v_p_int(val, p):
    v = 0
    x = abs(val)
    while x > 0 and x % p == 0:
        x //= p
        v += 1
    return v


def stirling_first_k_mod(N, k_max, mod):
    dp = [0] * (k_max + 1)
    dp[0] = 1
    for j in range(1, N):
        top = min(j, k_max)
        for k in range(top, 0, -1):
            dp[k] = (dp[k] + j * dp[k - 1]) % mod
    return dp


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        p, n, a, k = 37, 1, 23, 32
        B32 = sp.bernoulli(32)
        vb = v_p_int(int(B32.p), p) - v_p_int(int(B32.q), p)
        assert vb == 1
        mod = p ** 5
        dp = stirling_first_k_mod(a * p, k, mod)
        got = v_p_int(dp[k], p)
        assert got == 3 and got != n + vb
        # Negative check: a = 22 at p = 37, k = 32 DOES match n + vb = 2
        dp22 = stirling_first_k_mod(22 * p, k, mod)
        assert v_p_int(dp22[k], p) == 2
        print("OK t4-f-19", got, n + vb)
