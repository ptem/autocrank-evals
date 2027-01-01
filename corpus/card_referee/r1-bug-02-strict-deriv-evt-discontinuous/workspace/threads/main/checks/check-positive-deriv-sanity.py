"""Sanity check verifying f(b) > f(a) for elementary differentiable functions with f' > 0 on [a, b]."""
import math

cases = [
    ("exp(x) on [-1, 2]", -1.0, 2.0, math.exp, math.exp),
    ("x^3 + x on [-2, 3]", -2.0, 3.0, lambda x: x**3 + x, lambda x: 3 * x**2 + 1),
    ("log(2 + x) on [0, 5]", 0.0, 5.0, lambda x: math.log(2.0 + x), lambda x: 1.0 / (2.0 + x)),
    ("atan(x) on [-3, 3]", -3.0, 3.0, math.atan, lambda x: 1.0 / (1.0 + x * x)),
    ("2x + sin(x) on [0, 4]", 0.0, 4.0, lambda x: 2.0 * x + math.sin(x), lambda x: 2.0 + math.cos(x)),
]

for name, a, b, f, fp in cases:
    for k in range(201):
        t = a + (b - a) * k / 200.0
        assert fp(t) > 0.0, f"{name}: derivative not positive at {t}"
    assert f(b) > f(a), f"{name}: f(b) <= f(a)"

print(f"PASS: verified f(b) > f(a) across {len(cases)} differentiable functions with f' > 0")
