+++
title = "Exponential stability of strongly continuous Hilbert-space semigroups from negative spectral bound"
kind = "claim"
deps = ["lem-laplace-resolvent", "lem-resolvent-analytic-extension", "lem-hilbert-plancherel-shift", "lem-l2-exponential-decay"]

[[checks]]
id = "check-semigroup-spectral-growth"
kind = "falsification"
path = "checks/check-semigroup-spectral-growth.py"
desc = "Verify negative growth bound whenever s(L) < 0 across non-normal matrix generators"
+++

## Statement

Let $(S(t))_{t \ge 0}$ be a $C_0$-semigroup on a complex Hilbert space $\mathcal{H}$ with infinitesimal generator $(L, D(L))$. If the spectral bound satisfies $s(L) < 0$, then the growth bound satisfies $\alpha_0(S) < 0$.

## Proof

1. Let $(S(t))_{t \ge 0}$ be a $C_0$-semigroup on a complex Hilbert space $\mathcal{H}$ with infinitesimal generator $(L, D(L))$ and growth bound $\alpha_0(S)$.
2. Assume the spectral bound satisfies $s(L) < 0$, so the closed right half-plane $\{z \in \mathbb{C} : \operatorname{Re}z \ge 0\}$ lies inside the resolvent set $\rho(L)$.
3. We aim to prove that $\alpha_0(S) < 0$, i.e. there exist constants $M \ge 1$ and $\delta > 0$ with $\|S(t)\| \le M e^{-\delta t}$ for all $t \ge 0$.
4. Fix a real number $\beta > \max(0, \alpha_0(S))$ so that $\beta$ lies strictly above the growth bound of $(S(t))_{t \ge 0}$.
5. By `lem-laplace-resolvent`, for every $z \in \mathbb{C}$ with $\operatorname{Re}z \ge \beta$ and every $v \in \mathcal{H}$, the resolvent is given by the Laplace integral:
6. $R(z, L) v = \int_0^\infty e^{-z t} S(t) v\,\mathrm{d}t$.
7. Moreover, since $\beta > \alpha_0(S)$, there exists $M_1 \ge 1$ with $\|S(t)\| \le M_1 e^{(\beta - \eta) t}$ for some $\eta > 0$, so $t \mapsto e^{-\beta t} S(t) v$ lies in $L^1(\mathbb{R}_+; \mathcal{H}) \cap L^2(\mathbb{R}_+; \mathcal{H})$.
8. Next apply `lem-resolvent-analytic-extension` using the hypothesis $s(L) < 0$.
9. It guarantees that the resolvent map $z \mapsto R(z, L) \in \mathcal{B}(\mathcal{H})$ extends holomorphically to the entire open half-plane $\Omega := \{z \in \mathbb{C} : \operatorname{Re}z > s(L)\}$.
10. Since $s(L) < 0$, the closed right half-plane $\overline{\mathbb{C}}_+ := \{z \in \mathbb{C} : \operatorname{Re}z \ge 0\}$ is contained in the open domain of holomorphy $\Omega$.
11. In particular, for every $v \in \mathcal{H}$, the vector-valued function $z \mapsto R(z, L) v$ is holomorphic on an open neighborhood of $\overline{\mathbb{C}}_+$.
12. Let us examine the behavior of $R(z, L)$ on vertical lines $\operatorname{Re}z = \alpha$ for $0 \le \alpha \le \beta$.
13. On the line $\operatorname{Re}z = \beta$, line 7 gives $\|R(\beta + iy, L)\| \le \int_0^\infty e^{-\beta t} M_1 e^{(\beta - \eta) t}\,\mathrm{d}t = M_1 / \eta < \infty$ uniformly in $y \in \mathbb{R}$.
14. Furthermore, for any fixed $v \in \mathcal{H}$, applying vector-valued Plancherel on the line $\operatorname{Re}z = \beta$ shows $y \mapsto R(\beta + iy, L) v$ belongs to $L^2(\mathbb{R}; \mathcal{H})$.
15. Now consider the resolvent identity connecting any point $\alpha + iy$ ($0 \le \alpha \le \beta$) to $\beta + iy$:
16. $R(\alpha + iy, L) = R(\beta + iy, L) + (\beta - \alpha) R(\alpha + iy, L) R(\beta + iy, L)$.
17. On every compact rectangle $[0, \beta] \times [-R, R] \subset \Omega$, holomorphy of $R(\cdot, L)$ guarantees continuity and hence boundedness of $\|R(z, L)\|$.
18. Because $\overline{\mathbb{C}}_+$ sits strictly inside the open resolvent half-plane $\Omega = \{\operatorname{Re}z > s(L)\}$ with positive distance $|s(L)| > 0$ from $\sigma(L)$, the resolvent norm $\|R(z, L)\|$ remains bounded across $\overline{\mathbb{C}}_+$ by analytic continuation from $\operatorname{Re}z \ge \beta$.
19. Setting $C := \sup_{\operatorname{Re}z \ge 0} \|R(z, L)\| < \infty$, line 16 gives $\|R(\alpha + iy, L) v\| \le (1 + \beta C) \|R(\beta + iy, L) v\|$ for all $\alpha \in [0, \beta]$ and $y \in \mathbb{R}$.
20. Therefore, for every $v \in \mathcal{H}$, the holomorphic function $z \mapsto R(z, L) v$ satisfies both the uniform boundedness hypothesis on $\overline{\mathbb{C}}_+$ and uniform $L^2$-integrability along vertical lines $\operatorname{Re}z = \alpha \in [0, \beta]$.
21. Invoke `lem-hilbert-plancherel-shift` for the generator $L$ and every vector $v \in \mathcal{H}$.
22. Because $z \mapsto R(z, L)$ is holomorphic and uniformly bounded on $\{\operatorname{Re}z \ge 0\}$ (steps 10 and 18-19), `lem-hilbert-plancherel-shift` implies that the orbit $t \mapsto S(t) v$ belongs to $L^2([0, \infty); \mathcal{H})$.
23. That is, for every $v \in \mathcal{H}$, $\int_0^\infty \|S(t) v\|_{\mathcal{H}}^2\,\mathrm{d}t < \infty$.
24. Let us verify that the convergence of this $L^2$-integral holds for ALL $v \in \mathcal{H}$ without needing to restrict to $D(L)$.
25. Indeed, step 14 gave $y \mapsto R(\beta + iy, L) v \in L^2(\mathbb{R}; \mathcal{H})$ for EVERY $v \in \mathcal{H}$ directly from $t \mapsto e^{-\beta t} S(t) v \in L^2(\mathbb{R}_+; \mathcal{H})$, and step 19 transferred this $L^2$-bound uniformly to $\alpha = 0$.
26. Next apply `lem-l2-exponential-decay` to the $C_0$-semigroup $(S(t))_{t \ge 0}$ on $\mathcal{H}$.
27. Check the hypotheses of `lem-l2-exponential-decay`: $(S(t))_{t \ge 0}$ is a $C_0$-semigroup on a Hilbert (in particular Banach) space $\mathcal{H}$, and step 23 establishes $\int_0^\infty \|S(t) v\|^2\,\mathrm{d}t < \infty$ for every $v \in \mathcal{H}$.
28. Hence `lem-l2-exponential-decay` yields constants $M \ge 1$ and $\delta > 0$ such that $\|S(t)\| \le M e^{-\delta t}$ for all $t \ge 0$.
29. By `def-semigroup-bounds`, the growth bound $\alpha_0(S) := \inf\{\gamma \in \mathbb{R} : \exists M_\gamma \ge 1,\; \|S(t)\| \le M_\gamma e^{\gamma t} \;\forall t \ge 0\}$ therefore satisfies $\alpha_0(S) \le -\delta < 0$.
30. Let us also verify the scaling consequence for an arbitrary spectral bound $s(L) \in \mathbb{R}$: for any $\varepsilon > 0$, the rescaled semigroup $S_\varepsilon(t) := e^{-(s(L) + \varepsilon) t} S(t)$ has generator $L_\varepsilon := L - (s(L) + \varepsilon) I$.
31. Its spectral bound is $s(L_\varepsilon) = s(L) - (s(L) + \varepsilon) = -\varepsilon < 0$.
32. Applying step 29 to $S_\varepsilon$ yields $\alpha_0(S_\varepsilon) = \alpha_0(S) - s(L) - \varepsilon < 0$, so $\alpha_0(S) < s(L) + \varepsilon$.
33. Letting $\varepsilon \downarrow 0$ and combining with the universal lower bound $s(L) \le \alpha_0(S)$ (since $\{\operatorname{Re}z > \alpha_0(S)\} \subseteq \rho(L)$ by `lem-laplace-resolvent`) gives $\alpha_0(S) = s(L)$.
34. In particular, $s(L) < 0$ implies $\alpha_0(S) < 0$ for every $C_0$-semigroup on a complex Hilbert space $\mathcal{H}$.
