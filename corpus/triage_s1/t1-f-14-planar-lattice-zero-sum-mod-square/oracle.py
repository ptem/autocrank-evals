#!/usr/bin/env python3
"""Oracle for t1-f-14-planar-lattice-zero-sum-mod-square."""
import itertools
import sys


def has_valid_subseq(n, vecs):
    # Group multiplicities for fast exact enumeration
    counts = {}
    for v in vecs:
        counts[v] = counts.get(v, 0) + 1
    keys = list(counts.keys())
    mults = [counts[k] for k in keys]
    k_len = len(keys)
    n2 = n * n

    def dfs(idx, rem, sx, sy):
        if rem == 0:
            return (sx % n == 0 and sy % n == 0) and not (sx % n2 == 0 and sy % n2 == 0)
        if idx == k_len:
            return False
        vx, vy = keys[idx]
        hi = min(mults[idx], rem)
        for c in range(hi + 1):
            if dfs(idx + 1, rem - c, sx + c * vx, sy + c * vy):
                return True
        return False

    return dfs(0, n, 0, 0)


def check_witness(n, vecs):
    if n < 4 or len(vecs) < 4 * n + 1:
        return False
    for x, y in vecs:
        if x % n == 0 and y % n == 0:
            return False
    return not has_valid_subseq(n, vecs)


def discover_counterexample():
    n = 4
    # Search symmetric subsets of {-1, 0, 1}^2 \ {(0,0)} repeated (n-1) times
    pairs = [((1, 0), (-1, 0)), ((0, 1), (0, -1)), ((1, 1), (-1, -1)), ((1, -1), (-1, 1))]
    for comb in itertools.combinations(pairs, 3):
        base = [v for pair in comb for v in pair]
        vecs = base * (n - 1)
        if check_witness(n, vecs):
            return n, vecs
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n, vecs = discover_counterexample()
        assert check_witness(n, vecs)
        # Positive-only sequence of 17 copies of (1,0) fails to be a counterexample (sums to (4,0))
        assert not check_witness(4, [(1, 0)] * 17)
        print("OK t1-f-14", n, len(vecs))
