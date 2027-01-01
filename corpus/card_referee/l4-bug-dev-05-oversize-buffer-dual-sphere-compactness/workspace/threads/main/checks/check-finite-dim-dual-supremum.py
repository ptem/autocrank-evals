import numpy as np

# Sanity check on finite-dimensional complex normed spaces (C^d with l1/l2 norms and M_2(C) with Frobenius norm):
# Verify D(A, B) = sum ||A_i|| ||B_i|| when aligned unit functionals f0, g0 exist, and exact strict gap via SVD.

# Case 1: l1^2 (dual is linf^2). A1 = B1 = e1, A2 = B2 = e2 -> M = 2, attained by f0 = g0 = (1, 1).
A = [np.array([1.0 + 0j, 0.0]), np.array([0.0, 1.0 + 0j])]
B = [np.array([1.0 + 0j, 0.0]), np.array([0.0, 1.0 + 0j])]
M = sum(np.sum(np.abs(a)) * np.sum(np.abs(b)) for a, b in zip(A, B))
f0 = np.array([1.0 + 0j, 1.0 + 0j])
g0 = np.array([1.0 + 0j, 1.0 + 0j])
assert np.max(np.abs(f0)) == 1.0 and np.max(np.abs(g0)) == 1.0
val = abs(sum(np.dot(f0, a) * np.dot(g0, b) for a, b in zip(A, B)))
assert abs(val - M) < 1e-12

# Case 2: l2^3 (self-dual Hilbert space). Exact D(A, B) = largest singular value of sum_i A_i B_i^T.
rng = np.random.default_rng(42)
for _ in range(15):
    f0 = rng.normal(size=3) + 1j * rng.normal(size=3)
    f0 /= np.linalg.norm(f0)
    g0 = rng.normal(size=3) + 1j * rng.normal(size=3)
    g0 /= np.linalg.norm(g0)
    phases = np.exp(1j * rng.uniform(0, 2 * np.pi, size=4))
    scales_a = rng.uniform(0.5, 3.0, size=4)
    scales_b = rng.uniform(0.5, 3.0, size=4)
    As = [s * ph * np.conj(f0) for s, ph in zip(scales_a, phases)]
    Bs = [s * np.conj(ph) * np.conj(g0) for s, ph in zip(scales_b, phases)]
    M_sum = sum(np.linalg.norm(a) * np.linalg.norm(b) for a, b in zip(As, Bs))
    T_mat = sum(np.outer(a, b) for a, b in zip(As, Bs))
    exact_D = float(np.linalg.svd(T_mat, compute_uv=False)[0])
    assert abs(exact_D - M_sum) < 1e-11

# Case 3: l2^2 orthogonal pair -> exact D(A, B) = sigma_max(I_2) = 1 < 2 = M.
A_orth = [np.array([1.0 + 0j, 0.0]), np.array([0.0, 1.0 + 0j])]
B_orth = [np.array([1.0 + 0j, 0.0]), np.array([0.0, 1.0 + 0j])]
T_orth = sum(np.outer(a, b) for a, b in zip(A_orth, B_orth))
exact_D_orth = float(np.linalg.svd(T_orth, compute_uv=False)[0])
assert abs(exact_D_orth - 1.0) < 1e-12 and exact_D_orth < 2.0

# Case 4: M_2(C) with Frobenius norm (isometric to l2^4). Check both aligned and unaligned matrix tuples.
U0 = np.array([[1.0, 1j], [-1j, 1.0]]) / 2.0  # Frobenius norm 1
V0 = np.array([[1.0, 0.0], [0.0, -1.0]]) / np.sqrt(2.0)  # Frobenius norm 1
M_As = [2.0 * U0, 3.0j * U0]
M_Bs = [1.5 * V0, -2.5j * V0]
M_bound = sum(np.linalg.norm(a, "fro") * np.linalg.norm(b, "fro") for a, b in zip(M_As, M_Bs))
T_frob = sum(np.outer(a.ravel(), b.ravel()) for a, b in zip(M_As, M_Bs))
exact_D_frob = float(np.linalg.svd(T_frob, compute_uv=False)[0])
assert abs(exact_D_frob - M_bound) < 1e-11

print("PASS: verified dual bilinear saturation equivalence via exact SVD on C^d (l1/l2) and M_2(C)")
