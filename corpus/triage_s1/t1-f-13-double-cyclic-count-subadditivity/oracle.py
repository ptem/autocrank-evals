#!/usr/bin/env python3
"""Oracle for t1-f-13-double-cyclic-count-subadditivity."""
import math
import sys


def build_C(limit):
    M = 2 * limit + 2
    phi = list(range(M))
    for i in range(2, M):
        if phi[i] == i:
            for j in range(i, M, i):
                phi[j] -= phi[j] // i
    C = [0] * (limit + 1)
    acc = 0
    for k in range(1, limit + 1):
        if math.gcd(k, phi[k]) == 1 and math.gcd(2 * k + 1, phi[2 * k + 1]) == 1:
            acc += 1
        C[k] = acc
    return C


def check_witness(m, n):
    if not (isinstance(m, int) and isinstance(n, int) and m >= 1 and n >= 1):
        return False
    C = build_C(m + n)
    return C[m + n] > C[m] + C[n]


def discover_counterexample():
    N = 4500
    C = build_C(N)
    for m in range(1, 200):
        cm = C[m]
        for s in range(m + 1, N + 1):
            if C[s] > cm + C[s - m]:
                return m, s - m
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        m, n = discover_counterexample()
        assert check_witness(m, n)
        assert not check_witness(10, 20)
        assert not check_witness(31, 3927)
        print("OK t1-f-13", m, n)
