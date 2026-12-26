#!/usr/bin/env python3
"""Oracle for t1-f-03-erasure-channel-boolean-majority."""
import itertools
import sys
import numpy as np


def eval_objective(f_vals, n, p):
    # f_vals: array of length 2^n in {-1, 1} indexed by bitmask
    # Sum over Z in {-1, 0, 1}^n via subset mask S of revealed coords
    total = 0.0
    xs = np.arange(1 << n)
    for mask in range(1 << n):
        k = mask.bit_count()
        prob_mask = (p ** k) * ((1.0 - p) ** (n - k))
        # Group xs by (xs & mask)
        # Number of distinct revealed patterns is 2^k, each has 2^{n-k} completions
        # Conditional expectation for pattern r is mean(f_vals[xs & mask == r])
        # Sum_{r} (1/2^k) |mean| = (1/2^n) sum_r |sum_{x: x&mask==r} f(x)|
        sums = {}
        for x in range(1 << n):
            key = x & mask
            sums[key] = sums.get(key, 0) + int(f_vals[x])
        total += prob_mask * sum(abs(v) for v in sums.values()) / (1 << n)
    return total


def maj_vals(n):
    out = np.empty(1 << n, dtype=int)
    for x in range(1 << n):
        s = 2 * x.bit_count() - n
        out[x] = 1 if s > 0 else -1
    return out


def check_witness(f_vals, n, p):
    f_vals = np.asarray(f_vals, dtype=int)
    if n % 2 != 1 or not (0.0 < p < 0.5) or len(f_vals) != (1 << n):
        return False
    if not np.all(np.isin(f_vals, [-1, 1])) or int(np.sum(f_vals)) != 0:
        return False
    lhs = eval_objective(f_vals, n, p)
    rhs = eval_objective(maj_vals(n), n, p)
    return lhs > rhs + 1e-4


def discover_counterexample():
    n, p = 5, 0.4
    rhs = eval_objective(maj_vals(n), n, p)
    # Generic scan over small integer-weighted balanced LTFs on n=5
    for w in itertools.product((0, 1, 2), repeat=n):
        if sum(w) % 2 == 0 or sum(w) == 0:
            continue
        f = np.empty(1 << n, dtype=int)
        for x in range(1 << n):
            s = sum(w[i] * (1 if (x >> i) & 1 else -1) for i in range(n))
            f[x] = 1 if s > 0 else -1
        if int(np.sum(f)) == 0 and eval_objective(f, n, p) > rhs + 1e-4:
            return f, n, p
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        f, n, p = discover_counterexample()
        assert check_witness(f, n, p)
        # Dictator at n=3 must NOT beat Maj_3
        dict3 = np.array([1 if (x & 1) else -1 for x in range(8)])
        assert not check_witness(dict3, 3, 0.4)
        print("OK t1-f-03", eval_objective(f, n, p), eval_objective(maj_vals(n), n, p))
