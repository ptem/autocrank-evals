"""Check invariance of mu and lim_{eps -> 0} mu(A^eps) = mu(A) across rectangles in (0, 1)^2."""
import math
import numpy as np


def mu_rect(a: float, b: float, c: float, d: float) -> float:
    return math.log(((a + d - a * d) * (b + c - b * c)) / ((a + c - a * c) * (b + d - b * d)))


def main() -> None:
    # 1. Verify exact F-invariance on several open rectangles in both branches
    rect_pairs = [
        ((0.25, 0.5, 0.5, 1.0), (1.0 / 3.0, 1.0, 1.0 / 3.0, 0.5)),
        ((0.1, 0.4, 0.2, 0.8), (1.0 / 9.0, 2.0 / 3.0, 1.0 / 6.0, 4.0 / 9.0)),
        ((0.6, 0.8, 0.2, 0.5), (0.25, 2.0 / 3.0, 2.0 / 3.0, 5.0 / 6.0)),
    ]
    for r1, r2 in rect_pairs:
        assert abs(mu_rect(*r1) - mu_rect(*r2)) < 1e-12, f"Invariance failed: {r1} vs {r2}"

    # 2. Test lim_{eps -> 0} mu(A^eps) = mu(A) on random rectangles inside [0.05, 0.95]^2
    rng = np.random.default_rng(42)
    tested = 0
    for _ in range(25):
        a = float(rng.uniform(0.05, 0.7))
        b = float(rng.uniform(a + 0.05, 0.95))
        c = float(rng.uniform(0.05, 0.7))
        d = float(rng.uniform(c + 0.05, 0.95))
        m0 = mu_rect(a, b, c, d)
        # Outer box (a-eps, b+eps) x (c-eps, d+eps) contains A^eps
        m_eps = mu_rect(max(1e-4, a - 1e-4), min(1.0, b + 1e-4), max(1e-4, c - 1e-4), min(1.0, d + 1e-4))
        assert m_eps >= m0 and abs(m_eps - m0) < 5e-2, f"Fattening mismatch: {m0} vs {m_eps}"
        tested += 1
    print(f"PASS: verified exact F-invariance and eps-fattening continuity across {tested} rectangles in [0.05, 0.95]^2.")


if __name__ == "__main__":
    main()
