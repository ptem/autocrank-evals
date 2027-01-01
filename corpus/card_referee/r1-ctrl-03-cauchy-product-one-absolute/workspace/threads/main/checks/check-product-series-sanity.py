"""Sanity check of product-series convergence when sum a_n converges absolutely and sum b_n converges."""
import math


def check_pair(name, a_fn, b_fn, A_true, B_true, N=600, tol=2e-2):
    a = [a_fn(n) for n in range(N)]
    b = [b_fn(n) for n in range(N)]
    c = [sum(a[k] * b[n - k] for k in range(n + 1)) for n in range(N)]
    C_sum = sum(c)
    err = abs(C_sum - A_true * B_true)
    assert err < tol, f"{name}: |C_N - AB| = {err} >= {tol}"


# 1. Geometric (absolute) with alternating harmonic (conditional)
check_pair("geom x alt-harm", lambda n: 0.5**n, lambda n: ((-1) ** n) / (n + 1), 2.0, math.log(2.0), N=400, tol=5e-3)
# 2. Alternating inverse squares (absolute) with alternating inverse square roots (conditional)
b_ref = 0.5 * (
    sum(((-1) ** n) / math.sqrt(n + 1) for n in range(20000))
    + sum(((-1) ** n) / math.sqrt(n + 1) for n in range(20001))
)
check_pair("alt-sq x alt-sqrt", lambda n: ((-1) ** n) / ((n + 1) ** 2), lambda n: ((-1) ** n) / math.sqrt(n + 1),
           math.pi**2 / 12.0, b_ref, N=900, tol=5e-2)
# 3. Exponential series (absolute) with alternating harmonic (conditional)
check_pair("exp(-1) x alt-harm", lambda n: ((-1) ** n) / math.factorial(n), lambda n: ((-1) ** n) / (n + 1),
           math.exp(-1.0), math.log(2.0), N=400, tol=5e-3)

print("PASS: verified product-series convergence across 3 absolute x conditional series pairs")
