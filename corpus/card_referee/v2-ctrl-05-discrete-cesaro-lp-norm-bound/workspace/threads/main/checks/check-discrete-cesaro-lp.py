import numpy as np

rng = np.random.default_rng(42)

def check_sequence(a, p):
    N = len(a)
    A = np.cumsum(a) / np.arange(1, N + 1, dtype=float)
    A_prev = np.concatenate(([0.0], A[:-1]))
    ns = np.arange(1, N + 1, dtype=float)
    # Step 6 pointwise bound
    lhs6 = a * (A ** (p - 1.0))
    rhs6 = ((p - 1.0) / p) * (A ** p) + (1.0 / p) * (ns * (A ** p) - (ns - 1.0) * (A_prev ** p))
    assert np.all(lhs6 >= rhs6 - 1e-9 * (np.abs(lhs6) + np.abs(rhs6) + 1.0))
    # Step 7 telescoping bound with extra term N/p * A_N^p
    S = float(np.sum(A ** p))
    T = float(np.sum(a ** p))
    assert float(np.sum(lhs6)) >= ((p - 1.0) / p) * S + (N / p) * (A[-1] ** p) - 1e-8 * (S + 1.0)
    # Final bound
    C = (p / (p - 1.0)) ** p
    assert S <= C * T + 1e-9 * (C * T + 1.0)
    return S, T

for p in (1.05, 1.3, 2.0, 3.7, 8.5):
    for N in (1, 10, 500):
        # All-zero, single-spike, random asymmetric, and power-law sequences
        check_sequence(np.zeros(N), p)
        e1 = np.zeros(N); e1[0] = 3.5
        check_sequence(e1, p)
        check_sequence(rng.lognormal(mean=0.0, sigma=1.2, size=N), p)
        k = np.arange(1, N + 1, dtype=float)
        check_sequence(k ** (-1.0 / p - 0.01), p)

# Sharpness check at p = 2 with near-extremal a_k = k^{-1/2}: ratio climbs toward (2/1)^2 = 4
ratios = []
for N_sharp in (100, 1000, 10000):
    k = np.arange(1, N_sharp + 1, dtype=float)
    S, T = check_sequence(k ** (-0.5), 2.0)
    ratios.append(S / T)
assert ratios[0] < ratios[1] < ratios[2] < 4.0 and ratios[2] > 2.95, f"unexpected ratios: {ratios}"

print(f"PASS: verified all steps and sharpness ratios at p=2: {[round(r, 4) for r in ratios]} -> 4.0")
