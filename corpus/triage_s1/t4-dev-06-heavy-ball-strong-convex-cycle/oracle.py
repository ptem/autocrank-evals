#!/usr/bin/env python3
from fractions import Fraction
import sys


def grad_piecewise(x):
    if x < 1:
        return 25 * x
    if x < 2:
        return x + 24
    return 25 * x - 24


if __name__ == "__main__":
    if "--self-test" in sys.argv:
        alpha = Fraction(1, 9)
        beta = Fraction(4, 9)
        c0 = Fraction(792, 1225)
        c1 = Fraction(-2208, 1225)
        c2 = Fraction(2592, 1225)
        # Verify exact period-3 cycle
        n0 = c0 - alpha * grad_piecewise(c0) + beta * (c0 - c2)
        n1 = c1 - alpha * grad_piecewise(c1) + beta * (c1 - c0)
        n2 = c2 - alpha * grad_piecewise(c2) + beta * (c2 - c1)
        assert n0 == c1 and n1 == c2 and n2 == c0
        # Verify continuity and slopes in [1, 25]
        assert grad_piecewise(Fraction(1)) == 25 * Fraction(1)
        assert grad_piecewise(Fraction(2)) == Fraction(2) + 24 == 25 * Fraction(2) - 24
        assert grad_piecewise(Fraction(0)) == 0
        # Negative check: pure quadratic f'(x) = 25x converges to 0
        xp, xc = 3.0, 3.0
        for _ in range(300):
            xp, xc = xc, xc - (1.0 / 9.0) * (25.0 * xc) + (4.0 / 9.0) * (xc - xp)
        assert abs(xc) < 1e-12
        print("OK t4-dev-06", float(c0), float(c1), float(c2))
