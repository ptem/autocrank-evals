"""Exact exhaustive check of the two-generator coprime semigroup threshold."""
import math


def is_representable(n, a, b):
    """Return True iff n = a*x + b*y has a solution with integers x >= 0, y >= 0."""
    if n < 0:
        return False
    for x in range(n // a + 1):
        if (n - a * x) % b == 0:
            return True
    return False


def main():
    checked_pairs = 0
    zero_boundary_hits = 0
    for a in range(2, 19):
        for b in range(a + 1, 20):
            if math.gcd(a, b) != 1:
                continue
            checked_pairs += 1
            conductor = (a - 1) * (b - 1)
            forbid = a * b - a - b
            assert forbid == conductor - 1
            assert not is_representable(forbid, a, b), f"unexpected rep for {forbid} with ({a},{b})"
            for n in range(conductor, conductor + a * b + 6):
                assert is_representable(n, a, b), f"missing rep for {n} with ({a},{b})"
                if n % a == 0 or n % b == 0:
                    zero_boundary_hits += 1
    assert checked_pairs >= 80
    assert zero_boundary_hits > 0
    print(f"OK: verified {checked_pairs} coprime pairs with {zero_boundary_hits} zero-coordinate boundary hits")


if __name__ == "__main__":
    main()
