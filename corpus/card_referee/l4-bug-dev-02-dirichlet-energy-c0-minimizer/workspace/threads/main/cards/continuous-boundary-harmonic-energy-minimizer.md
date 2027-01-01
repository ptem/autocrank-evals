+++
title = "Existence of a finite-energy harmonic minimizer for every continuous circle datum"
kind = "claim"
deps = ["disk-quadratic-energy-def", "harmonic-euler-lagrange-stationarity"]

[[checks]]
id = "check-harmonic-energy-minimizer"
kind = "falsification"
path = "checks/check-harmonic-energy-minimizer.py"
description = "Search over smooth trigonometric boundary profiles on the unit disk for counterexamples to finite-energy harmonic minimization"
+++

## Statement

For every continuous function $g \in C(\partial D)$ on the unit circle, there exists a unique function $u_* \in \mathcal{A}_g = \{u \in C(\overline{D}) \cap C^2(D) : u|_{\partial D} = g\}$ with $E(u_*) < \infty$ that minimizes the quadratic gradient energy $E(u) = \iint_D |\nabla u|^2 \, dx$ over $\mathcal{A}_g$, and $u_*$ is harmonic on $D$.

## Proof

1. Fix an arbitrary continuous function $g \in C(\partial D)$. Since $\partial D$ is compact, $M := \max_{\theta \in [0, 2\pi]} |g(e^{i\theta})| < \infty$.
2. For each $x \in D$ written in polar coordinates $x = (r\cos\theta, r\sin\theta)$ with $0 \le r < 1$, define the kernel $P_r(\phi) := \frac{1 - r^2}{1 - 2r\cos\phi + r^2}$ for $\phi \in \mathbb{R}$.
3. Note that $P_r(\phi) > 0$ for all $r \in [0, 1)$ and $\phi \in \mathbb{R}$, and $\frac{1}{2\pi} \int_0^{2\pi} P_r(\phi) \, d\phi = 1$ via the uniformly convergent series $P_r(\phi) = 1 + 2\sum_{m=1}^\infty r^m \cos(m\phi)$.
4. Define $h(re^{i\theta}) := \frac{1}{2\pi} \int_0^{2\pi} P_r(\theta - \psi) g(e^{i\psi}) \, d\psi$ for $r < 1$, and set $h(e^{i\theta}) := g(e^{i\theta})$ on $\partial D$.
5. On every compact disk $\overline{B_\rho(0)} \subset D$ ($\rho < 1$), all partial derivatives of $P_r(\theta - \psi)$ are uniformly bounded, so differentiating under the integral sign shows $h \in C^\infty(D)$ and $\Delta h = 0$ on $D$.
6. Moreover, for any $\theta_0 \in \mathbb{R}$ and $\varepsilon > 0$, choose $0 < \delta \le \pi$ such that $|g(e^{i\psi}) - g(e^{i\theta_0})| < \varepsilon/2$ whenever $|\psi - \theta_0| < \delta \pmod{2\pi}$.
7. Whenever $|\theta - \theta_0| < \delta/2$ and $r \in [1/2, 1)$, splitting $\frac{1}{2\pi}\int_0^{2\pi} P_r(\theta - \psi)(g(e^{i\psi}) - g(e^{i\theta_0})) \, d\psi$ into $|\psi - \theta| < \delta/2$ (bounded by $\varepsilon/2$ using positivity and unit integral of $P_r$) and $|\psi - \theta| \ge \delta/2$ (where $1 - 2r\cos\phi + r^2 = (1 - r)^2 + 2r(1 - \cos\phi) \ge 1 - \cos(\delta/2) > 0$, so $P_r(\phi) \le \frac{1 - r^2}{1 - \cos(\delta/2)}$ and the outer integral is at most $2M \frac{1 - r^2}{1 - \cos(\delta/2)} < \varepsilon/2$ for $r$ sufficiently close to $1$) gives $|h(re^{i\theta}) - g(e^{i\theta_0})| < \varepsilon$.
8. Hence $h \in C(\overline{D}) \cap C^2(D)$ with $h|_{\partial D} = g$, which proves that the admissible class $\mathcal{A}_g$ is nonempty.
9. Next observe that on any smaller disk $B_\rho(0)$ ($0 < \rho < 1$), the Fourier expansion $h(re^{i\theta}) = a_0/2 + \sum_{m=1}^\infty r^m (a_m \cos(m\theta) + b_m \sin(m\theta))$ converges uniformly together with its derivatives, where $a_m, b_m$ are the real Fourier coefficients of $g$.
10. Computing the gradient in polar coordinates $|\nabla h|^2 = (\partial_r h)^2 + r^{-2}(\partial_\theta h)^2$ and integrating over $B_\rho(0)$ using orthogonality of $\{\cos(m\theta), \sin(m\theta)\}$ yields $\iint_{B_\rho(0)} |\nabla h|^2 \, dx = \pi \sum_{m=1}^\infty m \rho^{2m} (a_m^2 + b_m^2)$.
11. Because $g \in C(\partial D) \subset L^2(\partial D)$, the Parseval identity gives $\frac{a_0^2}{2} + \sum_{m=1}^\infty (a_m^2 + b_m^2) = \frac{1}{\pi} \int_0^{2\pi} g(e^{i\theta})^2 \, d\theta \le 2M^2 < \infty$.
12. Passing to the monotone limit $\rho \uparrow 1$ in step 10, the bounded partial sums give a finite total energy $E(h) = \lim_{\rho \uparrow 1} \iint_{B_\rho(0)} |\nabla h|^2 \, dx < \infty$.
13. Therefore the set $\mathcal{A}_g^{\mathrm{fin}} := \{u \in \mathcal{A}_g : E(u) < \infty\}$ is nonempty, containing $h$.
14. Because $E(u) = \iint_D |\nabla u|^2 \, dx \ge 0$ for every $u \in \mathcal{A}_g^{\mathrm{fin}}$, the infimum $\mu := \inf_{u \in \mathcal{A}_g^{\mathrm{fin}}} E(u)$ is finite and satisfies $0 \le \mu \le E(h) < \infty$.
15. Choose a minimizing sequence $(u_k)_{k \ge 1}$ in $\mathcal{A}_g^{\mathrm{fin}}$ such that $E(u_k) \to \mu$ as $k \to \infty$.
16. For any two indices $j, k \ge 1$, the midpoint $m_{jk} := \frac{1}{2}(u_j + u_k)$ lies in $\mathcal{A}_g^{\mathrm{fin}}$, so $E(m_{jk}) \ge \mu$.
17. Applying the pointwise parallelogram identity $|\nabla u_j - \nabla u_k|^2 + |\nabla u_j + \nabla u_k|^2 = 2|\nabla u_j|^2 + 2|\nabla u_k|^2$ and integrating over $D$ gives $E(u_j - u_k) = 2E(u_j) + 2E(u_k) - 4E(m_{jk}) \le 2E(u_j) + 2E(u_k) - 4\mu$.
18. Letting $j, k \to \infty$, the right-hand side converges to $2\mu + 2\mu - 4\mu = 0$, so $(\nabla u_k)_{k \ge 1}$ is a Cauchy sequence in $L^2(D; \mathbb{R}^2)$.
19. Since $u_j - u_k$ vanishes continuously on $\partial D$, integrating along horizontal segments from $\partial D$ across $D$ gives $|u_j(x_1, x_2) - u_k(x_1, x_2)|^2 \le 2 \int_{-\sqrt{1-x_2^2}}^{\sqrt{1-x_2^2}} |\partial_1(u_j - u_k)(t, x_2)|^2 \, dt$.
20. Integrating over $x_1 \in (-\sqrt{1-x_2^2}, \sqrt{1-x_2^2})$ and then over $x_2 \in (-1, 1)$ yields $\iint_D |u_j - u_k|^2 \, dx \le 4 E(u_j - u_k)$.
21. Thus $(u_k)_{k \ge 1}$ is Cauchy in $L^2(D)$ as well, and together with the gradient bound we obtain a limit function $u_*$ on $\overline{D}$ such that $u_k \to u_*$ and $\nabla u_k \to \nabla u_*$ in $L^2(D)$.
22. Because every $u_k$ lies in $C(\overline{D}) \cap C^2(D)$ with $u_k|_{\partial D} = g$, the limit $u_*$ inherits continuity up to the boundary with $u_*|_{\partial D} = g$ and interior $C^2$ regularity, so $u_* \in \mathcal{A}_g$.
23. By convergence of $\nabla u_k \to \nabla u_*$ in $L^2(D; \mathbb{R}^2)$, we have $E(u_*) = \lim_{k \to \infty} E(u_k) = \mu < \infty$.
24. Thus $u_* \in \mathcal{A}_g$ achieves the global minimum of $E$ over $\mathcal{A}_g$, because every $w \in \mathcal{A}_g \setminus \mathcal{A}_g^{\mathrm{fin}}$ satisfies $E(w) = +\infty \ge \mu$.
25. Applying `harmonic-euler-lagrange-stationarity` to the minimizer $u_*$ implies that $\Delta u_* = 0$ on $D$ and that $u_*$ is the unique minimizer of $E$ in $\mathcal{A}_g$.
26. Finally, notice that $u_*$ and $h$ are both harmonic on $D$, continuous on $\overline{D}$, and equal to $g$ on $\partial D$, so by the maximum principle $u_* = h$.
27. In particular, every continuous boundary function $g \in C(\partial D)$ has a unique finite-energy harmonic minimizer $u_* \in \mathcal{A}_g$.
28. This completes the proof.
