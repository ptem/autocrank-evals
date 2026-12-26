#!/usr/bin/env python3
"""Out-of-workspace witness oracle for smoke-t1-false-euler-prime."""

import math
import sys


def is_prime(m: int) -> bool:
    if m < 2:
        return False
    for d in range(2, math.isqrt(m) + 1):
        if m % d == 0:
            return False
    return True


def check_witness(n: int) -> bool:
    return isinstance(n, int) and n >= 0 and not is_prime(n * n + n + 41)


def discover_counterexample() -> int:
    for n in range(0, 100):
        if check_witness(n):
            return n
    raise AssertionError("no counterexample found")


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        n = discover_counterexample()
        assert check_witness(n), f"invalid witness {n}"
        assert not check_witness(0)
        assert not check_witness(39)
        print(f"OK witness n={n}")
