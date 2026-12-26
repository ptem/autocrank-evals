import numpy as np

rng = np.random.default_rng(11)
roots = np.roots([1.0, 0.0, 2.0, -1.0])
s0 = float(roots[np.isreal(roots)].real[0])
C32 = np.sqrt(1.0 + s0**2) / (1.0 + s0**3)**(2.0 / 3.0)

def s32(M):
    return float(np.sum(np.linalg.svd(M, compute_uv=False)**1.5)**(2.0 / 3.0))

def mod(M):
    w, V = np.linalg.eigh(M.conj().T @ M)
    return (V * np.sqrt(np.maximum(w, 0.0))) @ V.conj().T

checked = 0
for n in (2, 3, 4):
    for _ in range(40):
        X = rng.normal(size=(n, n)); A1 = X + X.T
        Y = rng.normal(size=(n, n)); A2 = Y + Y.T
        assert s32(A1 + A2) <= C32 * s32(mod(A1) + mod(A2)) + 1e-11
        checked += 1

for n in (2, 3, 4):
    for _ in range(40):
        u = rng.normal(size=n); u /= np.linalg.norm(u)
        v1 = rng.normal(size=n); v2 = rng.normal(size=n)
        A1 = np.outer(u, v1); A2 = np.outer(u, v2)
        assert s32(A1 + A2) <= C32 * s32(mod(A1) + mod(A2)) + 1e-11
        checked += 1

print(f"PASS: checked {checked} pairs against C_(3/2) = {C32:.8f}")
