import numpy as np

theta = np.linspace(0, 2 * np.pi, 2048, endpoint=False)
rng = np.random.default_rng(19)

def lp_norm(vals, p):
    return float(np.mean(np.abs(vals)**p)**(1.0 / p))

checked = 0
for p in (2, 4, 6):
    for _ in range(30):
        freqs = rng.integers(-8, 9, size=5)
        coeffs = rng.normal(size=5) + 1j * rng.normal(size=5)
        f = sum(c * np.exp(1j * n * theta) for n, c in zip(freqs, coeffs))
        g = sum(abs(c) * np.exp(1j * n * theta) for n, c in zip(freqs, coeffs))
        assert lp_norm(f, p) <= lp_norm(g, p) + 1e-10
        checked += 1

for _ in range(100):
    c = rng.normal(size=3) + 1j * rng.normal(size=3)
    f = c[0] + c[1] * np.exp(1j * theta) + c[2] * np.exp(2j * theta)
    g = abs(c[0]) + abs(c[1]) * np.exp(1j * theta) + abs(c[2]) * np.exp(2j * theta)
    assert lp_norm(f, 3.0) <= lp_norm(g, 3.0) + 1e-10
    checked += 1

print(f"PASS: checked {checked} trigonometric polynomials")
