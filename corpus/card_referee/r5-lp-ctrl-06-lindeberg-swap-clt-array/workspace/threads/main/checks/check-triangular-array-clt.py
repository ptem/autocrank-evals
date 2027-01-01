"""Sanity check on the C_b^3 ramp polynomial, E[|Z|^3] = sqrt(8/pi), and non-i.i.d. array CDF convergence."""
import math
import numpy as np


def psi(u: float) -> float:
    if u <= 0.0:
        return 1.0
    if u >= 1.0:
        return 0.0
    return 1.0 - 35.0 * u**4 + 84.0 * u**5 - 70.0 * u**6 + 20.0 * u**7


def exact_asymmetric_row(m: int) -> tuple[float, float, dict[float, float]]:
    """Asymmetric non-i.i.d. integer-weighted row: Y_k in {-1 (p=2/3), +2 (p=1/3)} with mean 0, var 2, weights w_k in {1, 2, 3} + 5 zeros."""
    weights = [1 + (k % 3) for k in range(m)] + [0] * 5
    scale = math.sqrt(sum(2 * w * w for w in weights))
    dist: dict[int, float] = {0: 1.0}
    for w in weights:
        if w == 0:
            continue
        nxt: dict[int, float] = {}
        for s_val, prob in dist.items():
            nxt[s_val - w] = nxt.get(s_val - w, 0.0) + prob * (2.0 / 3.0)
            nxt[s_val + 2 * w] = nxt.get(s_val + 2 * w, 0.0) + prob * (1.0 / 3.0)
        dist = nxt
    eps = 0.35
    ln_eps = 0.0
    for w in weights:
        if w == 0:
            continue
        x_lo, x_hi = -w / scale, 2.0 * w / scale
        if abs(x_lo) > eps:
            ln_eps += (2.0 / 3.0) * x_lo * x_lo
        if abs(x_hi) > eps:
            ln_eps += (1.0 / 3.0) * x_hi * x_hi
    cdfs = {}
    max_err = 0.0
    for t_val in (-1.0, 0.0, 0.5, 1.5):
        cdf_sn = sum(p for s_val, p in dist.items() if s_val / scale <= t_val + 1e-12)
        phi_t = 0.5 * (1.0 + math.erf(t_val / math.sqrt(2.0)))
        cdfs[t_val] = cdf_sn
        max_err = max(max_err, abs(cdf_sn - phi_t))
    return ln_eps, max_err, cdfs


def main() -> None:
    us = np.linspace(0.0, 1.0, 201)
    vals = [psi(float(u)) for u in us]
    assert vals[0] == 1.0 and vals[-1] == 0.0
    assert all(vals[i] >= vals[i + 1] - 1e-14 for i in range(len(vals) - 1))
    h = 1e-3
    for u in (0.0, 0.25, 0.5, 0.75, 1.0):
        d1 = -140.0 * (u**3) * ((1.0 - u) ** 3)
        d2 = -420.0 * (u**2) * ((1.0 - u) ** 2) * (1.0 - 2.0 * u)
        d3 = -840.0 * u * (1.0 - u) * (1.0 - 5.0 * u + 5.0 * u**2)
        if u in (0.0, 1.0):
            assert d1 == 0.0 and d2 == 0.0 and d3 == 0.0
        else:
            fd1 = (psi(u + h) - psi(u - h)) / (2.0 * h)
            fd2 = (psi(u + h) - 2.0 * psi(u) + psi(u - h)) / (h * h)
            fd3 = (psi(u + 2.0 * h) - 2.0 * psi(u + h) + 2.0 * psi(u - h) - psi(u - 2.0 * h)) / (2.0 * h**3)
            assert abs(d1 - fd1) < 1e-4 and abs(d2 - fd2) < 1e-3 and abs(d3 - fd3) < 2e-2
    xs = np.linspace(0.0, 12.0, 12001)
    dx = float(xs[1] - xs[0])
    ys = (2.0 / math.sqrt(2.0 * math.pi)) * (xs**3) * np.exp(-0.5 * xs**2)
    m3 = float((0.5 * (ys[0] + ys[-1]) + np.sum(ys[1:-1])) * dx)
    assert abs(m3 - math.sqrt(8.0 / math.pi)) < 1e-5 and m3 < 2.0
    e25_l, e25_err, cdfs25 = exact_asymmetric_row(25)
    e100_l, e100_err, _ = exact_asymmetric_row(100)
    e250_l, e250_err, _ = exact_asymmetric_row(250)
    assert abs(cdfs25[0.0] - 0.5) > 1e-3, "Expected genuine asymmetry at t=0"
    assert e25_l > 0.0 and e100_l == 0.0 and e250_l == 0.0
    assert e250_err < e100_err < e25_err and e250_err < 2e-2
    print(
        f"PASS: verified psi..psi^(3), E[|Z|^3]=sqrt(8/pi), L_n(0.35): {e25_l:.3f}->0, "
        f"and exact asymmetric CDF max error: {e25_err:.4f} -> {e100_err:.4f} -> {e250_err:.4f}."
    )


if __name__ == "__main__":
    main()
