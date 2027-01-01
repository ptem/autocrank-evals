"""Sanity check on right-half-plane resolvent bound M, decay rate omega_0 <= -1/M, and Plancherel L^2 orbit energy."""
import numpy as np
from scipy.linalg import expm


def check_resolvent_bound(A: np.ndarray, expect_sharp: bool = False) -> float:
    eigs = np.linalg.eigvals(A)
    imag_pts = np.unique(np.concatenate([np.linspace(-250.0, 250.0, 1001), eigs.imag]))
    n = A.shape[0]
    I = np.eye(n, dtype=complex)
    M_imag = max(float(np.linalg.norm(np.linalg.inv(1j * t * I - A), 2)) for t in imag_pts)
    # Check interior right half-plane points satisfy ||R(sigma + i*t, A)|| <= M_imag (maximum principle)
    for sigma in (0.01, 0.25, 2.0):
        m_sig = max(float(np.linalg.norm(np.linalg.inv((sigma + 1j * t) * I - A), 2)) for t in imag_pts[::5])
        assert m_sig <= M_imag + 1e-6, f"Right half-plane exceeded boundary M: {m_sig} > {M_imag}"
    omega0 = float(np.max(eigs.real))
    assert omega0 <= -1.0 / M_imag + 1e-6, f"Bound violated: omega0={omega0}, -1/M={-1.0/M_imag}"
    if expect_sharp:
        assert abs(omega0 - (-1.0 / M_imag)) < 1e-4, f"Expected sharp normal bound: {omega0} vs {-1.0/M_imag}"
    # Verify L^2 orbit integrability and Plancherel identity on a test vector x
    _trapz = getattr(np, "trapezoid", None) or np.trapz
    x = np.ones(n, dtype=complex) / np.sqrt(n)
    ts = np.linspace(0.0, 25.0, 501)
    dt = ts[1] - ts[0]
    l2_time = float(_trapz([np.linalg.norm(expm(t * A) @ x) ** 2 for t in ts], dx=dt))
    taus = np.linspace(-200.0, 200.0, 4001)
    dtau = taus[1] - taus[0]
    l2_freq = float(_trapz([np.linalg.norm(np.linalg.inv(1j * tau * I - A) @ x) ** 2 for tau in taus], dx=dtau)) / (2.0 * np.pi)
    assert abs(l2_time - l2_freq) / max(1.0, l2_time) < 2e-2, f"Plancherel mismatch: {l2_time} vs {l2_freq}"
    return M_imag


def main() -> None:
    normal_diag = np.diag([-0.7 + 2.0j, -1.5 - 3.0j, -2.0 + 0.0j])
    check_resolvent_bound(normal_diag, expect_sharp=True)
    blocks = [
        np.array([[-0.5, 3.0], [-3.0, -0.5]], dtype=complex),
        np.array([[-1.0, 4.0, 0.0], [0.0, -1.0, 4.0], [0.0, 0.0, -1.0]], dtype=complex),
        (-1.2 + 5.0j) * np.eye(5) + np.diag(np.full(4, 2.0), 1),
        np.array([[-0.8, 2.0, -1.0], [-2.0, -1.2, 0.5], [1.0, -0.5, -0.9]], dtype=complex),
    ]
    ms = [check_resolvent_bound(B) for B in blocks]
    print(f"PASS: verified sharp normal bound, right-half-plane M, omega_0 <= -1/M, and Plancherel L^2 identity across {len(blocks) + 1} generators (M={[round(x, 3) for x in ms]}).")


if __name__ == "__main__":
    main()
