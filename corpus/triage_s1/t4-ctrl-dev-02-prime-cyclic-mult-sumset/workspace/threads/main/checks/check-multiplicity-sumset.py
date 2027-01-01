#!/usr/bin/env python3
"""Falsification search for cumulative high-multiplicity sumset lower bound mod prime p."""
import random


def check_pair(p, A, B):
    counts = [0] * p
    for a in A:
        for b in B:
            counts[(a + b) % p] += 1
    max_r = min(len(A), len(B))
    total = 0
    for r in range(1, max_r + 1):
        s_r = sum(1 for c in counts if c >= r)
        total += s_r
        rhs = r * min(p, len(A) + len(B) - r)
        assert total >= rhs, f"violation p={p} r={r}: {total} < {rhs}"
    return total


def run_checks():
    # Exhaustive for small primes p = 2, 3, 5
    for p in (2, 3, 5):
        subsets = [[i for i in range(p) if (m >> i) & 1] for m in range(1, 1 << p)]
        for A in subsets:
            for B in subsets:
                check_pair(p, A, B)

    # Exact equality check on arithmetic progressions in Z/17Z
    p = 17
    A = [(3 * k) % p for k in range(6)]
    B = [(2 + 3 * k) % p for k in range(7)]
    counts = [0] * p
    for a in A:
        for b in B:
            counts[(a + b) % p] += 1
    for r in range(1, 7):
        lhs = sum(sum(1 for c in counts if c >= i) for i in range(1, r + 1))
        assert lhs == r * (len(A) + len(B) - r)

    # Random asymmetric and wrap-around subsets for p = 7, 11, 13, 17, 23
    rng = random.Random(101)
    for p in (7, 11, 13, 17, 23):
        for _ in range(120):
            ka = rng.randint(1, p)
            kb = rng.randint(1, p)
            A = rng.sample(range(p), ka)
            B = rng.sample(range(p), kb)
            check_pair(p, A, B)


if __name__ == "__main__":
    run_checks()
    print("PASS: exhaustive p<=5, AP exact equality, and 600 random wrap-around tests held")
