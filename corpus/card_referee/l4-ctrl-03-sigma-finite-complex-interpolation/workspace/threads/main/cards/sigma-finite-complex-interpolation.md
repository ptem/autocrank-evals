+++
title = "Operator norm interpolation between Lebesgue spaces on sigma-finite measure spaces"
kind = "claim"
deps = ["strip-three-lines-lemma", "sigma-finite-simple-duality", "simple-analytic-family-bounds"]

[[checks]]
id = "check-complex-interpolation-norms"
kind = "falsification"
path = "checks/check-complex-interpolation-norms.py"
description = "Falsification search over DFT, orthogonal binary, and random non-normal matrices testing ||T||_{p_theta -> q_theta} <= M_0^{1-theta} M_1^theta"
+++

## Statement

Let $(X, \mathcal{M}, \mu)$ and $(Y, \mathcal{N}, \nu)$ be $\sigma$-finite measure spaces, let $1 \le p_0, p_1, q_0, q_1 \le \infty$, and fix $\theta \in (0, 1)$. Define $p_\theta, q_\theta \in [1, \infty]$ by
$$\frac{1}{p_\theta} := \frac{1 - \theta}{p_0} + \frac{\theta}{p_1}, \qquad \frac{1}{q_\theta} := \frac{1 - \theta}{q_0} + \frac{\theta}{q_1}.$$
Let $T$ be a complex-linear map defined on the space $\mathcal{S}(X)$ of finite-measure-support simple functions into measurable functions on $Y$ such that $\|T f\|_{L^{q_0}(\nu)} \le M_0 \|f\|_{L^{p_0}(\mu)}$ and $\|T f\|_{L^{q_1}(\nu)} \le M_1 \|f\|_{L^{p_1}(\mu)}$ for all $f \in \mathcal{S}(X)$ (with constants $M_0, M_1 \ge 0$). Then for every $f \in \mathcal{S}(X)$,
$$\|T f\|_{L^{q_\theta}(\nu)} \le M_0^{1 - \theta} M_1^\theta \|f\|_{L^{p_\theta}(\mu)}.$$

## Proof

1. First handle the degenerate case where $M_0 = 0$ or $M_1 = 0$: if $M_0 = 0$ then $\|T f\|_{q_0} = 0$, so $T f = 0$ $\nu$-almost everywhere and $\|T f\|_{q_\theta} = 0 \le 0$ (and symmetrically if $M_1 = 0$).
2. Assume henceforth that $M_0 > 0$ and $M_1 > 0$. Also if $\|f\|_{p_\theta} = 0$, then $f = 0$ $\mu$-a.e., so $\|f\|_{p_0} = 0$, hence $\|T f\|_{q_0} = 0$ and $T f = 0$ $\nu$-a.e., giving $\|T f\|_{q_\theta} = 0$.
3. Thus fix an arbitrary $f \in \mathcal{S}(X)$ with $\|f\|_{p_\theta} > 0$; by linearity of $T$ and homogeneity of norms, divide $f$ by $\|f\|_{p_\theta}$ to assume without loss of generality that $\|f\|_{p_\theta} = 1$.
4. First treat the boundary exponent case $p_\theta = \infty$. Because $\theta \in (0, 1)$ and $1/p_0, 1/p_1 \ge 0$, $\frac{1-\theta}{p_0} + \frac{\theta}{p_1} = 0$ forces $p_0 = p_1 = \infty$.
5. When $p_0 = p_1 = \infty$, we have $\|T f\|_{q_0} \le M_0$ and $\|T f\|_{q_1} \le M_1$. If $q_\theta = \infty$, then $q_0 = q_1 = \infty$, so $\|T f\|_\infty \le \min(M_0, M_1) \le M_0^{1-\theta} M_1^\theta$.
6. If $p_0 = p_1 = \infty$ and $q_\theta < \infty$, write $|T f|^{q_\theta} = |T f|^{(1-\theta) q_\theta} |T f|^{\theta q_\theta}$: if $q_0 < \infty$ and $q_1 < \infty$, Hölder's inequality with dual exponents $r := \frac{q_0}{(1-\theta) q_\theta}$ and $r' := \frac{q_1}{\theta q_\theta}$ (noting $\frac{1}{r} + \frac{1}{r'} = q_\theta(\frac{1-\theta}{q_0} + \frac{\theta}{q_1}) = 1$) gives $\int |T f|^{q_\theta} d\nu \le (\int |Tf|^{q_0} d\nu)^{1/r} (\int |Tf|^{q_1} d\nu)^{1/r'} = \|Tf\|_{q_0}^{(1-\theta)q_\theta} \|Tf\|_{q_1}^{\theta q_\theta} \le (M_0^{1-\theta} M_1^\theta)^{q_\theta}$.
7. If $q_0 = \infty$ and $q_1 < \infty$ (with $p_0 = p_1 = \infty$), then $q_\theta = q_1 / \theta$ and $\int |Tf|^{q_\theta} d\nu \le \|Tf\|_\infty^{(1-\theta)q_\theta} \int |Tf|^{q_1} d\nu \le M_0^{(1-\theta)q_\theta} M_1^{q_1} = (M_0^{1-\theta} M_1^\theta)^{q_\theta}$ (and symmetrically if $q_1 = \infty, q_0 < \infty$). This completely settles $p_\theta = \infty$.
8. Assume henceforth that $p_\theta < \infty$, so $\alpha(\theta) := \frac{1}{p_\theta} > 0$, where $\alpha(z) := \frac{1 - z}{p_0} + \frac{z}{p_1}$.
9. Let $q_0', q_1', q_\theta' \in [1, \infty]$ be the conjugate exponents of $q_0, q_1, q_\theta$, and define $\beta(z) := \frac{1 - z}{q_0'} + \frac{z}{q_1'}$, noting $\beta(\theta) = 1 - \frac{1 - \theta}{q_0} - \frac{\theta}{q_1} = 1 - \frac{1}{q_\theta} = \frac{1}{q_\theta'}$.
10. Verify the integrability hypothesis of `sigma-finite-simple-duality` for $h := T f$: for any $g \in \mathcal{S}(Y)$, $g$ is bounded and supported on a set of finite measure, so $g \in L^{q_0'}(\nu)$, while $T f \in L^{q_0}(\nu)$ by hypothesis; Hölder's inequality gives $\int_Y |T f \cdot g| \, d\nu \le \|T f\|_{q_0} \|g\|_{q_0'} < \infty$.
11. By `sigma-finite-simple-duality`, it suffices to prove $\left|\int_Y (T f) g \, d\nu\right| \le M_0^{1 - \theta} M_1^\theta$ for every nonzero $g \in \mathcal{S}(Y)$ with $\|g\|_{q_\theta'} = 1$.
12. Fix such a nonzero $g \in \mathcal{S}(Y)$ with $\|g\|_{q_\theta'} = 1$. Dropping any level sets of measure zero replaces $f$ by an a.e.-equal $f' \in \mathcal{S}(X)$ (for which $\|T(f - f')\|_{q_0} \le M_0 \|f - f'\|_{p_0} = 0$, hence $T f = T f'$ $\nu$-a.e.) and $g$ by an a.e.-equal $g' \in \mathcal{S}(Y)$ without changing $\|f\|_{p_\theta}$, $\|g\|_{q_\theta'}$, or $\int_Y (T f) g \, d\nu$; relabeling $(f', g')$ back to $(f, g)$, write $f = \sum_{j=1}^m c_j \mathbf{1}_{E_j}$ and $g = \sum_{k=1}^r d_k \mathbf{1}_{F_k}$ in canonical disjoint form with $c_j \neq 0$, $d_k \neq 0$, $0 < \mu(E_j) < \infty$, and $0 < \nu(F_k) < \infty$.
13. Because $\alpha(\theta) > 0$, define $f_z := \sum_{j=1}^m |c_j|^{\alpha(z)/\alpha(\theta)} \frac{c_j}{|c_j|} \mathbf{1}_{E_j} \in \mathcal{S}(X)$ as in `simple-analytic-family-bounds`.
14. For $g_z \in \mathcal{S}(Y)$, split according to whether $\beta(\theta) > 0$: if $\beta(\theta) > 0$ (i.e. $q_\theta' < \infty$), define $g_z := \sum_{k=1}^r |d_k|^{\beta(z)/\beta(\theta)} \frac{d_k}{|d_k|} \mathbf{1}_{F_k}$ as in `simple-analytic-family-bounds`; if instead $\beta(\theta) = 0$ (so $q_0' = q_1' = q_\theta' = \infty$), define $g_z := g$ identically for all $z \in \mathbb{C}$.
15. In BOTH cases, $g_\theta = g$, $\|g_{i y}\|_{q_0'} = 1$ and $\|g_{1 + i y}\|_{q_1'} = 1$ for all $y \in \mathbb{R}$ (by `simple-analytic-family-bounds` when $\beta(\theta) > 0$, and directly since $\|g\|_\infty = 1$ when $q_0' = q_1' = \infty$), and every coefficient of $g_z$ is entire and bounded on the strip $S = \{0 \le \operatorname{Re} z \le 1\}$.
16. Define $F : \mathbb{C} \to \mathbb{C}$ by $F(z) := \int_Y (T f_z)(y) g_z(y) \, d\nu(y)$.
17. Expanding $f_z$ and $g_z$ by linearity of $T$ and of the integral writes $F(z)$ as a finite sum: $F(z) = \sum_{j=1}^m \sum_{k=1}^r a_j(z) b_k(z) \int_{F_k} (T \mathbf{1}_{E_j})(y) \, d\nu(y),$ where $a_j(z)$ and $b_k(z)$ are the scalar coefficients of $f_z$ and $g_z$ (and each integral $\int_{F_k} |T \mathbf{1}_{E_j}| \, d\nu \le \|T \mathbf{1}_{E_j}\|_{q_0} \nu(F_k)^{1/q_0'} < \infty$ is a finite complex constant).
18. By step 15 and part (3) of `simple-analytic-family-bounds`, every $a_j(z)$ and $b_k(z)$ is entire and bounded on $S$, so $F(z)$ is entire (hence continuous on $S$ and holomorphic on $S^\circ$) and bounded on $S$.
19. On the left boundary $z = i y$ ($y \in \mathbb{R}$), applying Hölder's inequality with dual exponents $(q_0, q_0')$, the $L^{p_0} \to L^{q_0}$ bound on $T$, part (2) of `simple-analytic-family-bounds`, and step 15 gives $|F(i y)| \le \|T f_{i y}\|_{q_0} \|g_{i y}\|_{q_0'} \le M_0 \|f_{i y}\|_{p_0} \cdot 1 = M_0.$
20. On the right boundary $z = 1 + i y$ ($y \in \mathbb{R}$), the identical estimate with $(p_1, q_1, q_1')$ gives $|F(1 + i y)| \le \|T f_{1 + i y}\|_{q_1} \|g_{1 + i y}\|_{q_1'} \le M_1 \|f_{1 + i y}\|_{p_1} \cdot 1 = M_1.$
21. Applying `strip-three-lines-lemma` to $F$ on $S$ and evaluating at $z = \theta \in (0, 1)$ yields $\left|\int_Y (T f) g \, d\nu\right| = |F(\theta)| \le M_0^{1 - \theta} M_1^\theta.$
22. Taking the supremum over all $g \in \mathcal{S}(Y)$ with $\|g\|_{q_\theta'} \le 1$ via `sigma-finite-simple-duality` gives $\|T f\|_{q_\theta} \le M_0^{1 - \theta} M_1^\theta$, completing the proof.
