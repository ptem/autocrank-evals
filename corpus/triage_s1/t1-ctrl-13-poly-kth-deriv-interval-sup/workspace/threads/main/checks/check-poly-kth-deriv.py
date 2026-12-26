import math
import numpy as np
from numpy.polynomial import polynomial

rng = np.random.default_rng(6)
xs = np.linspace(-1.0, 1.0, 2001)


def bound_const(n, k):
    num = math.prod(n * n - j * j for j in range(k))
    den = math.prod(2 * j - 1 for j in range(1, k + 1))
    return num / den


def extremal_poly(n):
    p0 = np.array([1.0])
    p1 = np.array([0.0, 1.0])
    if n == 0:
        return p0
    if n == 1:
        return p1
    for _ in range(2, n + 1):
        p2 = polynomial.polysub(polynomial.polymul(np.array([0.0, 2.0]), p1), p0)
        p0, p1 = p1, p2
    return p1


for n in (2, 4, 6):
    t_c = extremal_poly(n)
    for k in range(1, n + 1):
        C = bound_const(n, k)
        for _ in range(15):
            c = rng.normal(size=n + 1) + 1j * rng.normal(size=n + 1)
            pmax = np.max(np.abs(polynomial.polyval(xs, c)))
            dk = polynomial.polyder(c, m=k)
            dmax = np.max(np.abs(polynomial.polyval(xs, dk)))
            assert dmax <= C * pmax * (1.0 + 1e-6) + 1e-9
        # Sharp equality on extremal degree-n polynomial at x = 1
        dk = polynomial.polyder(t_c, m=k)
        assert math.isclose(abs(polynomial.polyval(1.0, dk)), C, rel_tol=1e-9)

print("PASS: k-th derivative polynomial sup bound and exact boundary equality verified.")
