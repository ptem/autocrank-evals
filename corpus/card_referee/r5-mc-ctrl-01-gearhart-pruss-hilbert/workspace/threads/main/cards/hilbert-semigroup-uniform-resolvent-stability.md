+++
title = "Exponential stability of Hilbert-space semigroups from uniform right-half-plane resolvent bound"
kind = "claim"
deps = ["lem-laplace-resolvent", "lem-resolvent-analytic-extension", "lem-hilbert-plancherel-shift", "lem-l2-exponential-decay"]

[[checks]]
id = "check-uniform-resolvent-decay"
kind = "sanity"
path = "checks/check-uniform-resolvent-decay.py"
desc = "Verify right-half-plane resolvent bound M, sharp normal case, omega_0 <= -1/M, and Plancherel L^2 orbit energy"
+++

## Statement

Let $(T(t))_{t \ge 0}$ be a $C_0$-semigroup on a complex Hilbert space $H$ with infinitesimal generator $(A, D(A))$. If $\{\lambda \in \mathbb{C} : \operatorname{Re}\lambda > 0\} \subseteq \rho(A)$ and $\sup_{\operatorname{Re}\lambda > 0} \|R(\lambda, A)\| < \infty$, then the growth bound satisfies $\omega_0(T) < 0$.

## Proof

1. Let $(T(t))_{t \ge 0}$ be a $C_0$-semigroup on a complex Hilbert space $H$ with infinitesimal generator $(A, D(A))$ and growth bound $\omega_0(T)$.
2. Assume that the open right half-plane $\mathbb{C}_+ := \{\lambda \in \mathbb{C} : \operatorname{Re}\lambda > 0\}$ lies in $\rho(A)$ and that $M := \sup_{\operatorname{Re}\lambda > 0} \|R(\lambda, A)\| < \infty$.
3. We prove first that $\overline{\mathbb{C}}_+ = \{\operatorname{Re}\lambda \ge 0\} \subseteq \rho(A)$ with the uniform bound $\sup_{\operatorname{Re}\lambda \ge 0} \|R(\lambda, A)\| \le M$.
4. Indeed, fix any $\tau \in \mathbb{R}$ and consider $\lambda_0 := \varepsilon + i\tau \in \mathbb{C}_+$ with $0 < \varepsilon < (2 M)^{-1}$.
5. By `lem-resolvent-analytic-extension`, the Neumann series $R(\lambda, A) = \sum_{k=0}^\infty (\lambda_0 - \lambda)^k R(\lambda_0, A)^{k+1}$ converges whenever $|\lambda - \lambda_0| < \|R(\lambda_0, A)\|^{-1}$.
6. Because $\|R(\lambda_0, A)\| \le M$, we have $\|R(\lambda_0, A)\|^{-1} \ge M^{-1} > 2 \varepsilon > \varepsilon = |i\tau - \lambda_0|$.
7. Therefore $i\tau \in \rho(A)$ for every $\tau \in \mathbb{R}$, and by continuity of $\lambda \mapsto R(\lambda, A)$ as $\varepsilon \downarrow 0$, $\|R(i\tau, A)\| = \lim_{\varepsilon \downarrow 0} \|R(\varepsilon + i\tau, A)\| \le M$.
8. Combining this boundary bound with step 2 gives $\overline{\mathbb{C}}_+ \subseteq \rho(A)$ and $\sup_{\operatorname{Re}\lambda \ge 0} \|R(\lambda, A)\| \le M < \infty$.
9. Furthermore, the exact same Neumann-series radius $M^{-1}$ shows that the open strip $\{\operatorname{Re}\lambda > -M^{-1}\}$ lies in $\rho(A)$, with $\|R(\lambda, A)\| \le 2 M$ for all $\operatorname{Re}\lambda \ge -(2 M)^{-1}$.
10. Fix a real number $\omega > \max(0, \omega_0(T))$ strictly above the growth bound $\omega_0(T)$.
11. By `lem-laplace-resolvent`, for every $\lambda \in \mathbb{C}$ with $\operatorname{Re}\lambda \ge \omega$ and every $x \in H$, $R(\lambda, A) x = \int_0^\infty e^{-\lambda t} T(t) x\,\mathrm{d}t$.
12. Because $\omega > \omega_0(T)$, there exist $C_1 \ge 1$ and $\eta > 0$ with $\|T(t)\| \le C_1 e^{(\omega - \eta) t}$ for all $t \ge 0$, so $t \mapsto e^{-\omega t} T(t) x$ belongs to $L^1([0, \infty); H) \cap L^2([0, \infty); H)$.
13. In particular, for every $x \in H$, the Fourier-Laplace transform $\tau \mapsto R(\omega + i\tau, A) x$ belongs to $L^2(\mathbb{R}; H)$.
14. Now connect any point $\alpha + i\tau$ ($0 \le \alpha \le \omega$, $\tau \in \mathbb{R}$) to $\omega + i\tau$ via the first resolvent identity:
15. $R(\alpha + i\tau, A) x = R(\omega + i\tau, A) x + (\omega - \alpha) R(\alpha + i\tau, A) R(\omega + i\tau, A) x$.
16. Taking norms and applying the uniform bound $\|R(\alpha + i\tau, A)\| \le M$ from step 8 yields:
17. $\|R(\alpha + i\tau, A) x\|_H \le (1 + (\omega - \alpha) M) \|R(\omega + i\tau, A) x\|_H \le (1 + \omega M) \|R(\omega + i\tau, A) x\|_H$.
18. Squaring and integrating over $\tau \in \mathbb{R}$ shows $\sup_{0 \le \alpha \le \omega} \int_{-\infty}^\infty \|R(\alpha + i\tau, A) x\|_H^2\,\mathrm{d}\tau \le (1 + \omega M)^2 \int_{-\infty}^\infty \|R(\omega + i\tau, A) x\|_H^2\,\mathrm{d}\tau < \infty$.
19. Thus ALL hypotheses of `lem-hilbert-plancherel-shift` are explicitly verified: $\overline{\mathbb{C}}_+ \subseteq \rho(A)$ and $\sup_{\operatorname{Re}\lambda \ge 0} \|R(\lambda, A)\| \le M < \infty$ (step 8).
20. Invoking `lem-hilbert-plancherel-shift` therefore proves that for every $x \in H$, the orbit $t \mapsto T(t) x$ belongs to $L^2([0, \infty); H)$.
21. That is, $\int_0^\infty \|T(t) x\|_H^2\,\mathrm{d}t < \infty$ for every $x \in H$.
22. Next apply `lem-l2-exponential-decay` to $(T(t))_{t \ge 0}$ on the Hilbert space $H$.
23. Since step 21 establishes $\int_0^\infty \|T(t) x\|^2\,\mathrm{d}t < \infty$ for every $x \in H$, `lem-l2-exponential-decay` yields constants $K \ge 1$ and $\delta > 0$ such that $\|T(t)\| \le K e^{-\delta t}$ for all $t \ge 0$.
24. By `def-semigroup-bounds`, it follows immediately that $\omega_0(T) \le -\delta < 0$.
25. Moreover, check the quantitative shift consequence of step 9: for any $0 < \gamma < M^{-1}$, the rescaled semigroup $T_\gamma(t) := e^{\gamma t} T(t)$ has generator $A_\gamma := A + \gamma I$.
26. For $\operatorname{Re}\lambda > 0$, $\lambda - \gamma$ satisfies $\operatorname{Re}(\lambda - \gamma) > -\gamma > -M^{-1}$, so $R(\lambda, A_\gamma) = R(\lambda - \gamma, A)$ is uniformly bounded on $\mathbb{C}_+$ (explicitly $\|R(\lambda, A_\gamma)\| \le M / (1 - \gamma M)$ by the Neumann series at $\operatorname{Re}\lambda + i\operatorname{Im}\lambda$).
27. Applying steps 3-24 to $T_\gamma$ gives $\omega_0(T_\gamma) = \omega_0(T) + \gamma < 0$, hence $\omega_0(T) < -\gamma$ for every $0 < \gamma < M^{-1}$, yielding the sharp bound $\omega_0(T) \le -M^{-1} < 0$.
28. Verify the edge case $H = \{0\}$: $\omega_0(T) = -\infty < 0$ trivially.
29. Verify the edge case $M = 0$: impossible when $H \neq \{0\}$ since $(\lambda I - A) R(\lambda, A) = I \neq 0$, so $M > 0$ whenever $H \neq \{0\}$ and $(2M)^{-1} > 0$ in step 4 is well-defined.
30. Thus $\mathbb{C}_+ \subseteq \rho(A)$ and $\sup_{\operatorname{Re}\lambda > 0} \|R(\lambda, A)\| < \infty$ imply $\omega_0(T) < 0$, completing the proof.
