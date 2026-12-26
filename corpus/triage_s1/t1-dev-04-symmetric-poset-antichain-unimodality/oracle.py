#!/usr/bin/env python3
"""Oracle for t1-dev-04-symmetric-poset-antichain-unimodality."""
import math
import sys


def ordinal_sum_antichain_poly(rank_sizes):
    # Ordinal sum of antichains of sizes w_0, ..., w_r:
    # Every nonempty antichain lies inside a single rank!
    max_w = max(rank_sizes)
    a = [0] * (max_w + 1)
    a[0] = 1
    for w in rank_sizes:
        for k in range(1, w + 1):
            a[k] += math.comb(w, k)
    return a


def is_unimodal(seq):
    peak = False
    for i in range(len(seq) - 1):
        if seq[i] > seq[i + 1]:
            peak = True
        elif peak and seq[i] < seq[i + 1]:
            return False
    return True


def check_witness(rank_sizes):
    r = len(rank_sizes) - 1
    if r < 1 or any(w < 1 for w in rank_sizes):
        return False
    if rank_sizes != list(reversed(rank_sizes)):
        return False
    if not is_unimodal(rank_sizes):
        return False
    # Ordinal sum of antichains is always connected (r >= 1) and strongly Sperner
    a = ordinal_sum_antichain_poly(rank_sizes)
    return not is_unimodal(a)


def discover_counterexample():
    for c in range(1, 8):
        for w in range(2, 10):
            ranks = [1] * c + [w] + [1] * c
            if check_witness(ranks):
                return ranks
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        ranks = discover_counterexample()
        assert check_witness(ranks)
        # Small Boolean lattice / small ordinal sum holds
        assert not check_witness([1, 3, 3, 1])
        assert not check_witness([1, 2, 1])
        print("OK t1-dev-04", ranks, ordinal_sum_antichain_poly(ranks))
