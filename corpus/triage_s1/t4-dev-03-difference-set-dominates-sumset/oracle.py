#!/usr/bin/env python3
import random
import sys


def sum_diff_sizes(A):
    S = {a + b for a in A for b in A}
    D = {a - b for a in A for b in A}
    return len(S), len(D)


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        A = {0, 2, 3, 4, 7, 11, 12, 14}
        s, d = sum_diff_sizes(A)
        assert s == 26 and d == 25 and d < s
        rng = random.Random(19)
        for _ in range(200):
            B = set(rng.sample(range(25), 7))
            sb, db = sum_diff_sizes(B)
            assert db >= sb
        print("OK t4-dev-03", s, d)
