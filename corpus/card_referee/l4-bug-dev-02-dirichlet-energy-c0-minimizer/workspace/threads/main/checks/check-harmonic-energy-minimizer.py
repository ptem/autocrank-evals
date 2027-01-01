import numpy as np

# Search over smooth trigonometric boundary data on partial D:
# g(theta) = a0/2 + sum_{m=1}^M (a_m cos(m theta) + b_m sin(m theta)).
# Its harmonic extension h has exact gradient energy E(h) = pi * sum_{m=1}^M m (a_m^2 + b_m^2).
# Check that smooth perturbations h + eps * (1 - r^2) * q(x, y) strictly increase energy.
rng = np.random.default_rng(2026)

# Radial and angular quadrature grid on unit disk
nr, nt = 60, 128
r_nodes, r_weights = np.polynomial.legendre.leggauss(nr)
r = 0.5 * (r_nodes + 1.0)
wr = 0.5 * r_weights
theta = np.linspace(0.0, 2.0 * np.pi, nt, endpoint=False)
dtheta = 2.0 * np.pi / nt
R, T = np.meshgrid(r, theta, indexing="ij")
W = (wr[:, None] * R) * dtheta  # r dr dtheta

for trial in range(25):
    M = int(rng.integers(1, 9))
    a = rng.normal(0.0, 1.0 / (np.arange(1, M + 1) ** 1.5))
    b = rng.normal(0.0, 1.0 / (np.arange(1, M + 1) ** 1.5))
    exact_energy = float(np.pi * np.sum(np.arange(1, M + 1) * (a**2 + b**2)))
    assert np.isfinite(exact_energy) and exact_energy >= 0.0

    # Evaluate grad h on grid
    hr = np.zeros_like(R)
    ht_over_r = np.zeros_like(R)
    for m in range(1, M + 1):
        rm1 = R ** (m - 1)
        cm = np.cos(m * T)
        sm = np.sin(m * T)
        hr += m * rm1 * (a[m - 1] * cm + b[m - 1] * sm)
        ht_over_r += m * rm1 * (-a[m - 1] * sm + b[m - 1] * cm)

    num_energy = float(np.sum(W * (hr**2 + ht_over_r**2)))
    assert abs(num_energy - exact_energy) < 1e-6 * (1.0 + exact_energy)

    # Test zero-boundary perturbation phi(r, theta) = (1 - r^2) * (c0 + c1*r*cos(theta))
    c0, c1 = rng.normal(0.0, 0.5, size=2)
    phir = -2.0 * R * (c0 + c1 * R * np.cos(T)) + (1.0 - R**2) * c1 * np.cos(T)
    phit_over_r = -(1.0 - R**2) * c1 * np.sin(T)
    for eps in (-0.3, 0.3):
        pert_energy = float(
            np.sum(W * ((hr + eps * phir) ** 2 + (ht_over_r + eps * phit_over_r) ** 2))
        )
        assert pert_energy >= num_energy - 1e-9

print("PASS: no counterexample found across 25 random smooth trigonometric boundary profiles")
