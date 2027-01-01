+++
title = "Exponential stability of Hilbert-space semigroups from uniform right-half-plane resolvent bound"
kind = "claim"
deps = ["lem-laplace-resolvent", "lem-resolvent-analytic-extension", "lem-hilbert-plancherel-shift", "lem-l2-exponential-decay"]

[[checks]]
id = "check-uniform-resolvent-decay"
kind = "sanity"
path = "checks/check-uniform-resolvent-decay.py"
desc = "Verify right-half-plane resolvent bound M, sharp normal case, alpha_0 <= -1/M, and Plancherel L^2 orbit energy"
+++

## Statement

Let $(S(t))_{t \ge 0}$ be a $C_0$-semigroup on a complex Hilbert space $\mathcal{H}$ with infinitesimal generator $(L, D(L))$. If $\{z \in \mathbb{C} : \operatorname{Re}z > 0\} \subseteq \rho(L)$ and $\sup_{\operatorname{Re}z > 0} \|R(z, L)\| < \infty$, then the growth bound satisfies $\alpha_0(S) < 0$.

## Proof

1. Let $(S(t))_{t \ge 0}$ be a $C_0$-semigroup on a complex Hilbert space $\mathcal{H}$ with infinitesimal generator $(L, D(L))$ and growth bound $\alpha_0(S)$.
2. Assume that the open right half-plane $\mathbb{C}_+ := \{z \in \mathbb{C} : \operatorname{Re}z > 0\}$ lies in $\rho(L)$ and that $M := \sup_{\operatorname{Re}z > 0} \|R(z, L)\| < \infty$.
3. We prove first that $\overline{\mathbb{C}}_+ = \{\operatorname{Re}z \ge 0\} \subseteq \rho(L)$ with the uniform bound $\sup_{\operatorname{Re}z \ge 0} \|R(z, L)\| \le M$.
4. Indeed, fix any $y \in \mathbb{R}$ and consider $z_0 := \varepsilon + iy \in \mathbb{C}_+$ with $0 < \varepsilon < (2 M)^{-1}$.
5. By `lem-resolvent-analytic-extension`, the Neumann series $R(z, L) = \sum_{k=0}^\infty (z_0 - z)^k R(z_0, L)^{k+1}$ converges whenever $|z - z_0| < \|R(z_0, L)\|^{-1}$.
6. Because $\|R(z_0, L)\| \le M$, we have $\|R(z_0, L)\|^{-1} \ge M^{-1} > 2 \varepsilon > \varepsilon = |iy - z_0|$.
7. Therefore $iy \in \rho(L)$ for every $y \in \mathbb{R}$, and by continuity of $z \mapsto R(z, L)$ as $\varepsilon \downarrow 0$, $\|R(iy, L)\| = \lim_{\varepsilon \downarrow 0} \|R(\varepsilon + iy, L)\| \le M$.
8. Combining this boundary bound with step 2 gives $\overline{\mathbb{C}}_+ \subseteq \rho(L)$ and $\sup_{\operatorname{Re}z \ge 0} \|R(z, L)\| \le M < \infty$.
9. Furthermore, the exact same Neumann-series radius $M^{-1}$ shows that the open strip $\{\operatorname{Re}z > -M^{-1}\}$ lies in $\rho(L)$, with $\|R(z, L)\| \le 2 M$ for all $\operatorname{Re}z \ge -(2 M)^{-1}$.
10. Fix a real number $\beta > \max(0, \alpha_0(S))$ strictly above the growth bound $\alpha_0(S)$.
11. By `lem-laplace-resolvent`, for every $z \in \mathbb{C}$ with $\operatorname{Re}z \ge \beta$ and every $v \in \mathcal{H}$, $R(z, L) v = \int_0^\infty e^{-z t} S(t) v\,\mathrm{d}t$.
12. Because $\beta > \alpha_0(S)$, there exist $C_1 \ge 1$ and $\eta > 0$ with $\|S(t)\| \le C_1 e^{(\beta - \eta) t}$ for all $t \ge 0$, so $t \mapsto e^{-\beta t} S(t) v$ belongs to $L^1([0, \infty); \mathcal{H}) \cap L^2([0, \infty); \mathcal{H})$.
13. In particular, for every $v \in \mathcal{H}$, the Fourier-Laplace transform $y \mapsto R(\beta + iy, L) v$ belongs to $L^2(\mathbb{R}; \mathcal{H})$.
14. Now connect any point $\alpha + iy$ ($0 \le \alpha \le \beta$, $y \in \mathbb{R}$) to $\beta + iy$ via the first resolvent identity:
15. $R(\alpha + iy, L) v = R(\beta + iy, L) v + (\beta - \alpha) R(\alpha + iy, L) R(\beta + iy, L) v$.
16. Taking norms and applying the uniform bound $\|R(\alpha + iy, L)\| \le M$ from step 8 yields:
17. $\|R(\alpha + iy, L) v\|_{\mathcal{H}} \le (1 + (\beta - \alpha) M) \|R(\beta + iy, L) v\|_{\mathcal{H}} \le (1 + \beta M) \|R(\beta + iy, L) v\|_{\mathcal{H}}$.
18. Squaring and integrating over $y \in \mathbb{R}$ shows $\sup_{0 \le \alpha \le \beta} \int_{-\infty}^\infty \|R(\alpha + iy, L) v\|_{\mathcal{H}}^2\,\mathrm{d}y \le (1 + \beta M)^2 \int_{-\infty}^\infty \|R(\beta + iy, L) v\|_{\mathcal{H}}^2\,\mathrm{d}y < \infty$.
19. Thus ALL hypotheses of `lem-hilbert-plancherel-shift` are explicitly verified: $\overline{\mathbb{C}}_+ \subseteq \rho(L)$ and $\sup_{\operatorname{Re}z \ge 0} \|R(z, L)\| \le M < \infty$ (step 8).
20. Invoking `lem-hilbert-plancherel-shift` therefore proves that for every $v \in \mathcal{H}$, the orbit $t \mapsto S(t) v$ belongs to $L^2([0, \infty); \mathcal{H})$.
21. That is, $\int_0^\infty \|S(t) v\|_{\mathcal{H}}^2\,\mathrm{d}t < \infty$ for every $v \in \mathcal{H}$.
22. Next apply `lem-l2-exponential-decay` to $(S(t))_{t \ge 0}$ on the Hilbert space $\mathcal{H}$.
23. Since step 21 establishes $\int_0^\infty \|S(t) v\|^2\,\mathrm{d}t < \infty$ for every $v \in \mathcal{H}$, `lem-l2-exponential-decay` yields constants $K \ge 1$ and $\delta > 0$ such that $\|S(t)\| \le K e^{-\delta t}$ for all $t \ge 0$.
24. By `def-semigroup-bounds`, it follows immediately that $\alpha_0(S) \le -\delta < 0$.
25. Moreover, check the quantitative shift consequence of step 9: for any $0 < \gamma < M^{-1}$, the rescaled semigroup $S_\gamma(t) := e^{\gamma t} S(t)$ has generator $L_\gamma := L + \gamma I$.
26. For $\operatorname{Re}z > 0$, $z - \gamma$ satisfies $\operatorname{Re}(z - \gamma) > -\gamma > -M^{-1}$, so $R(z, L_\gamma) = R(z - \gamma, L)$ is uniformly bounded on $\mathbb{C}_+$ (explicitly $\|R(z, L_\gamma)\| \le M / (1 - \gamma M)$ by the Neumann series at $\operatorname{Re}z + i\operatorname{Im}z$).
27. Applying steps 3-24 to $S_\gamma$ gives $\alpha_0(S_\gamma) = \alpha_0(S) + \gamma < 0$, hence $\alpha_0(S) < -\gamma$ for every $0 < \gamma < M^{-1}$, yielding the sharp bound $\alpha_0(S) \le -M^{-1} < 0$.
28. Verify the edge case $\mathcal{H} = \{0\}$: $\alpha_0(S) = -\infty < 0$ trivially.
29. Verify the edge case $M = 0$: impossible when $\mathcal{H} \neq \{0\}$ since $(z I - L) R(z, L) = I \neq 0$, so $M > 0$ whenever $\mathcal{H} \neq \{0\}$ and $(2M)^{-1} > 0$ in step 4 is well-defined.
30. Thus $\mathbb{C}_+ \subseteq \rho(L)$ and $\sup_{\operatorname{Re}z > 0} \|R(z, L)\| < \infty$ imply $\alpha_0(S) < 0$, completing the proof.
