from fractions import Fraction
import sympy

for p in sympy.primerange(5, 150):
    s = sum((Fraction(1, k) for k in range(1, p)), Fraction(0))
    assert s.numerator % (p * p) == 0, f"failed at p={p}"

# Confirm sharpness at p = 2, 3
assert Fraction(1, 1).numerator % 4 != 0
assert (Fraction(1, 1) + Fraction(1, 2)).numerator % 9 != 0
print("PASS: verified p^2 | numerator for all primes 5 <= p < 150")
