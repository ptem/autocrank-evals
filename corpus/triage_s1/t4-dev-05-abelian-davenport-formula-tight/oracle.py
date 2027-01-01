#!/usr/bin/env python3
import sys


def has_zero_sum_subseq(mods, seq):
    # Track reachable sums as tuples
    reachable = set()
    zero = tuple(0 for _ in mods)
    for g in seq:
        nxt = {g}
        for s in reachable:
            nxt.add(tuple((s[i] + g[i]) % mods[i] for i in range(len(mods))))
        if zero in nxt:
            return True
        reachable |= nxt
    return False


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        mods = (2, 2, 2, 2, 6)
        d_star = 1 + sum(m - 1 for m in mods)
        assert d_star == 10
        seq = [
            (1, 1, 0, 0, 1),
            (0, 0, 0, 1, 4),
            (1, 0, 1, 0, 4),
            (1, 1, 1, 1, 1),
            (0, 1, 0, 1, 4),
            (0, 1, 1, 1, 4),
            (1, 1, 1, 0, 4),
            (0, 1, 1, 1, 1),
            (0, 1, 0, 0, 1),
            (1, 1, 0, 0, 4),
        ]
        assert len(seq) == d_star
        assert not has_zero_sum_subseq(mods, seq)
        # Negative check: any 4 elements in (Z/2)^3 (D* = 4) have a zero-sum subsequence
        # Check a maximal-length 3-element basis plus any 4th vector
        basis = [(1, 0, 0), (0, 1, 0), (0, 0, 1)]
        for x in range(2):
            for y in range(2):
                for z in range(2):
                    assert has_zero_sum_subseq((2, 2, 2), basis + [(x, y, z)])
        print("OK t4-dev-05", len(seq), d_star)
