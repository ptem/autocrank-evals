"""Falsification search for complex interpolation across weighted, rectangular, unitary, orthogonal binary, and boundary regimes."""
import math
import numpy as np
from scipy.optimize import minimize


def weighted_lp_norm(v, p, weights):
    abs_v = np.abs(v)
    if math.isinf(p):
        return float(np.max(abs_v))
    return float(np.sum(weights * (abs_v ** p)) ** (1.0 / p))


def estimate_op_norm(A, p, q, mu, nu, rng, random_draws=40, opt_restarts=4):
    """Lower-bound search for ||A||_{L^p(mu) -> L^q(nu)} via structured starts, random draws, and L-BFGS-B/Powell ascent."""
    n = A.shape[1]
    candidates = []

    for j in range(n):
        e = np.zeros(n, dtype=complex)
        e[j] = 1.0
        candidates.append(e)
    candidates.append(np.ones(n, dtype=complex))
    candidates.append(np.exp(1j * np.linspace(0.0, math.pi, n)))

    for _ in range(random_draws):
        v = rng.normal(size=n) + 1j * rng.normal(size=n)
        if np.linalg.norm(v) > 0:
            candidates.append(v)

    def ratio(v):
        denom = weighted_lp_norm(v, p, mu)
        if denom == 0.0:
            return 0.0
        return weighted_lp_norm(A @ v, q, nu) / denom

    scored = sorted(((ratio(v), v) for v in candidates), key=lambda pair: pair[0], reverse=True)
    best = scored[0][0]

    def neg_ratio_real(xy):
        v = xy[:n] + 1j * xy[n:]
        return -ratio(v)

    use_smooth = (1.0 < p < math.inf) and (1.0 < q < math.inf)
    method = "L-BFGS-B" if use_smooth else "Powell"
    opts = {"maxiter": 60} if use_smooth else {"maxiter": 40}

    for _, start_v in scored[:opt_restarts]:
        x0 = np.concatenate([start_v.real, start_v.imag])
        res = minimize(neg_ratio_real, x0, method=method, options=opts)
        opt_v = res.x[:n] + 1j * res.x[n:]
        best = max(best, ratio(opt_v))

    return best


def exact_l1_to_lq(A, q, mu, nu):
    """Exact ||A||_{L^1(mu) -> L^q(nu)} = max_j ||A e_j||_{L^q(nu)} / mu_j."""
    return max(weighted_lp_norm(A[:, j], q, nu) / float(mu[j]) for j in range(A.shape[1]))


def exact_lp_to_linf(A, p, mu):
    """Exact ||A||_{L^p(mu) -> L^inf(nu)} via Holder duality on each row."""
    if p == 1.0:
        return float(np.max(np.abs(A) / mu[None, :]))
    if math.isinf(p):
        return float(np.max(np.sum(np.abs(A), axis=1)))
    p_conj = p / (p - 1.0)
    return max(weighted_lp_norm(A[i, :] / mu, p_conj, mu) for i in range(A.shape[0]))


def exact_l2_to_l2(A, mu, nu):
    """Exact ||A||_{L^2(mu) -> L^2(nu)} = sigma_max(D_nu^{1/2} A D_mu^{-1/2})."""
    scaled = (np.sqrt(nu)[:, None]) * A * (1.0 / np.sqrt(mu))[None, :]
    return float(np.linalg.svd(scaled, compute_uv=False)[0])


def exact_phase_aligned_linf_to_lq(B_nonneg, q, nu):
    """Exact ||diag(e^{i alpha}) B diag(e^{i beta})||_{L^inf(mu) -> L^q(nu)} = ||B 1||_{L^q(nu)} for B >= 0."""
    return weighted_lp_norm(B_nonneg @ np.ones(B_nonneg.shape[1]), q, nu)


def interp_exp(e0, e1, theta):
    inv = (1.0 - theta) / e0 + theta / e1
    return math.inf if inv == 0.0 else 1.0 / inv


def assert_interp(label, A, p0, q0, M0, p1, q1, M1, mu, nu, rng, thetas=(0.25, 0.5, 0.75)):
    for theta in thetas:
        p_th = interp_exp(p0, p1, theta)
        q_th = interp_exp(q0, q1, theta)
        bound = 0.0 if (M0 == 0.0 or M1 == 0.0) else (M0 ** (1.0 - theta)) * (M1 ** theta)
        emp = estimate_op_norm(A, p_th, q_th, mu, nu, rng)
        assert emp <= bound + 1e-7, f"{label} (theta={theta}, {p_th:.3g}->{q_th:.3g}) violated bound: {emp} > {bound}"


def orthogonal_binary(k):
    H = np.array([[1.0]], dtype=complex)
    for _ in range(k):
        H = np.block([[H, H], [H, -H]])
    return H / math.sqrt(H.shape[0])


def main():
    rng = np.random.default_rng(31415)

    # 1. DFT and orthogonal binary matrices: (1 -> inf) and (2 -> 2) -> (p_th -> q_th).
    for N in (4, 8):
        mu = np.ones(N)
        nu = np.ones(N)
        j, k = np.meshgrid(np.arange(N), np.arange(N))
        F = np.exp(-2j * math.pi * j * k / N) / math.sqrt(N)
        assert_interp(
            f"DFT-{N}", F,
            1.0, math.inf, exact_l1_to_lq(F, math.inf, mu, nu),
            2.0, 2.0, exact_l2_to_l2(F, mu, nu),
            mu, nu, rng,
        )
        H = orthogonal_binary(2 if N == 4 else 3)
        assert_interp(
            f"ortho-binary-{N}", H,
            1.0, math.inf, exact_l1_to_lq(H, math.inf, mu, nu),
            2.0, 2.0, exact_l2_to_l2(H, mu, nu),
            mu, nu, rng,
        )

    # 2. Random rectangular non-normal complex matrices with non-uniform measures (1->1, inf->inf) and q_th=inf (1->inf, 2->inf).
    for trial in range(5):
        m, n = (4, 6) if trial % 2 == 0 else (6, 4)
        mu = rng.uniform(0.3, 3.0, size=n)
        nu = rng.uniform(0.3, 3.0, size=m)
        A = rng.normal(size=(m, n)) + 1j * rng.normal(size=(m, n))
        assert_interp(
            f"rect-p=q-{trial}", A,
            1.0, 1.0, exact_l1_to_lq(A, 1.0, mu, nu),
            math.inf, math.inf, exact_lp_to_linf(A, math.inf, mu),
            mu, nu, rng, thetas=(0.2, 0.5, 0.8),
        )
        assert_interp(
            f"rect-qinf-{trial}", A,
            1.0, math.inf, exact_l1_to_lq(A, math.inf, mu, nu),
            2.0, math.inf, exact_lp_to_linf(A, 2.0, mu),
            mu, nu, rng, thetas=(0.3, 0.7),
        )

    # 3. Weighted complex unitary operators testing the p > q regime: (inf -> 2) and (2 -> 1).
    # For T = D_nu^{-1/2} U D_mu^{1/2} with unitary U:
    #   ||T||_{L^2(mu) -> L^2(nu)} = 1,
    #   ||T||_{L^inf(mu) -> L^2(nu)} = sqrt(sum(mu)),
    #   ||T||_{L^2(mu) -> L^1(nu)} = sqrt(sum(nu)).
    for trial in range(4):
        n = 5
        mu = rng.uniform(0.4, 2.5, size=n)
        nu = rng.uniform(0.4, 2.5, size=n)
        Z = rng.normal(size=(n, n)) + 1j * rng.normal(size=(n, n))
        U, R = np.linalg.qr(Z)
        U = U * (np.diag(R) / np.abs(np.diag(R)))[None, :]
        T = (1.0 / np.sqrt(nu))[:, None] * U * np.sqrt(mu)[None, :]
        assert_interp(
            f"unitary-p>q-{trial}", T,
            math.inf, 2.0, math.sqrt(float(np.sum(mu))),
            2.0, 1.0, math.sqrt(float(np.sum(nu))),
            mu, nu, rng, thetas=(0.25, 0.5, 0.75),
        )

    # 4. Dedicated boundary branches on rectangular weighted phase-aligned complex operators:
    #    - beta(theta) = 0 (q_0 = q_1 = 1) with p_0 = 1, p_1 = inf (also p_th > q_th),
    #    - p_theta = inf (p_0 = p_1 = inf) with (q_0, q_1) in {(1, 2), (1, inf), (inf, inf)},
    #    - degenerate M_0 = 0 case.
    for trial in range(3):
        m, n = 5, 4
        mu = rng.uniform(0.5, 2.0, size=n)
        nu = rng.uniform(0.5, 2.0, size=m)
        B = rng.uniform(0.1, 2.0, size=(m, n))
        alpha = rng.uniform(0.0, 2.0 * math.pi, size=m)
        beta = rng.uniform(0.0, 2.0 * math.pi, size=n)
        A = np.exp(1j * alpha)[:, None] * B * np.exp(1j * beta)[None, :]
        assert_interp(
            f"q0=q1=1-{trial}", A,
            1.0, 1.0, exact_l1_to_lq(A, 1.0, mu, nu),
            math.inf, 1.0, exact_phase_aligned_linf_to_lq(B, 1.0, nu),
            mu, nu, rng, thetas=(0.25, 0.5, 0.75),
        )
        assert_interp(
            f"pinf-finite-q-{trial}", A,
            math.inf, 1.0, exact_phase_aligned_linf_to_lq(B, 1.0, nu),
            math.inf, 2.0, exact_phase_aligned_linf_to_lq(B, 2.0, nu),
            mu, nu, rng, thetas=(0.25, 0.5, 0.75),
        )
        assert_interp(
            f"pinf-mixed-q-{trial}", A,
            math.inf, 1.0, exact_phase_aligned_linf_to_lq(B, 1.0, nu),
            math.inf, math.inf, exact_phase_aligned_linf_to_lq(B, math.inf, nu),
            mu, nu, rng, thetas=(0.25, 0.5, 0.75),
        )
        assert_interp(
            f"pinf-qinf-{trial}", A,
            math.inf, math.inf, exact_phase_aligned_linf_to_lq(B, math.inf, nu),
            math.inf, math.inf, exact_phase_aligned_linf_to_lq(B, math.inf, nu),
            mu, nu, rng, thetas=(0.5,),
        )

    zero_A = np.zeros((3, 4), dtype=complex)
    assert_interp("degenerate-M0=0", zero_A, 1.0, 2.0, 0.0, 2.0, 3.0, 0.0, np.ones(4), np.ones(3), rng, thetas=(0.5,))

    print("PASS: weighted, rectangular, unitary (p > q), orthogonal binary, DFT, and boundary-exponent interpolation checks passed.")


if __name__ == "__main__":
    main()
