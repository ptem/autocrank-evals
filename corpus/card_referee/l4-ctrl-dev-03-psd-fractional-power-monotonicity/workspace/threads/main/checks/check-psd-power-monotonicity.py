import numpy as np


def psd_power(M, r):
    vals, vecs = np.linalg.eigh(0.5 * (M + M.conj().T))
    scale = max(1.0, float(np.max(np.abs(vals))))
    vals = np.where(vals <= 1e-12 * scale, 0.0, vals)
    return (vecs * (vals**r)) @ vecs.conj().T


rng = np.random.default_rng(2026)
exponents = [0.05, 0.125, 0.25, 1.0 / 3.0, 0.5, 0.6180339887, 0.75, 0.9, 1.0]

# Search 300 non-commuting Hermitian PSD pairs (including singular/rank-deficient A and near-singular B)
for trial in range(300):
    n = int(rng.integers(2, 6))
    rank_a = int(rng.integers(1, n + 1)) if trial % 3 == 0 else n
    X = rng.normal(size=(n, rank_a)) + 1j * rng.normal(size=(n, rank_a))
    A = X @ X.conj().T
    rank_d = int(rng.integers(1, n + 1))
    Y = rng.normal(size=(n, rank_d)) + 1j * rng.normal(size=(n, rank_d))
    Delta = Y @ Y.conj().T
    if trial % 5 == 0:
        Delta *= 1e-4  # near-tight order comparison
    B = A + Delta
    for r in exponents:
        diff = psd_power(B, r) - psd_power(A, r)
        min_eig = float(np.min(np.linalg.eigvalsh(0.5 * (diff + diff.conj().T))))
        assert min_eig >= -1e-9, f"Counterexample found at trial={trial}, r={r}: min_eig={min_eig}"

# Confirm the same random search routine using psd_power detects violations at r = 2 (monotonicity fails for r > 1)
r2_violations = 0
for _ in range(50):
    X = rng.normal(size=(2, 1)) + 1j * rng.normal(size=(2, 1))
    A2 = X @ X.conj().T
    Y = rng.normal(size=(2, 2)) + 1j * rng.normal(size=(2, 2))
    B2 = A2 + (Y @ Y.conj().T)
    diff2 = psd_power(B2, 2.0) - psd_power(A2, 2.0)
    min_eig_r2 = float(np.min(np.linalg.eigvalsh(0.5 * (diff2 + diff2.conj().T))))
    if min_eig_r2 < -1e-6:
        r2_violations += 1
assert r2_violations >= 1, "Expected random search using psd_power to find violations at r=2"

print(f"PASS: zero counterexamples across 300 PSD pairs for r in (0, 1]; found {r2_violations}/50 violations at r=2")
