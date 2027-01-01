+++
title = "Exponential stability of strongly continuous Hilbert-space semigroups from negative spectral bound"
kind = "claim"
deps = ["lem-laplace-resolvent", "lem-resolvent-analytic-extension", "lem-hilbert-plancherel-shift", "lem-l2-exponential-decay"]

[[checks]]
id = "check-semigroup-spectral-growth"
kind = "falsification"
path = "checks/check-semigroup-spectral-growth.py"
desc = "Verify negative growth bound whenever s(A) < 0 across non-normal matrix generators"
+++

## Statement

Let $(T(t))_{t \ge 0}$ be a $C_0$-semigroup on a complex Hilbert space $H$ with infinitesimal generator $(A, D(A))$. If the spectral bound satisfies $s(A) < 0$, then the growth bound satisfies $\omega_0(T) < 0$.

## Proof

1. Let $(T(t))_{t \ge 0}$ be a $C_0$-semigroup on a complex Hilbert space $H$ with infinitesimal generator $(A, D(A))$ and growth bound $\omega_0(T)$.
2. Assume the spectral bound satisfies $s(A) < 0$, so the closed right half-plane $\{\lambda \in \mathbb{C} : \operatorname{Re}\lambda \ge 0\}$ lies inside the resolvent set $\rho(A)$.
3. We aim to prove that $\omega_0(T) < 0$, i.e. there exist constants $M \ge 1$ and $\delta > 0$ with $\|T(t)\| \le M e^{-\delta t}$ for all $t \ge 0$.
4. Fix a real number $\omega > \max(0, \omega_0(T))$ so that $\omega$ lies strictly above the growth bound of $(T(t))_{t \ge 0}$.
5. By `lem-laplace-resolvent`, for every $\lambda \in \mathbb{C}$ with $\operatorname{Re}\lambda \ge \omega$ and every $x \in H$, the resolvent is given by the Laplace integral:
6. $R(\lambda, A) x = \int_0^\infty e^{-\lambda t} T(t) x\,\mathrm{d}t$.
7. Moreover, since $\omega > \omega_0(T)$, there exists $M_1 \ge 1$ with $\|T(t)\| \le M_1 e^{(\omega - \eta) t}$ for some $\eta > 0$, so $t \mapsto e^{-\omega t} T(t) x$ lies in $L^1(\mathbb{R}_+; H) \cap L^2(\mathbb{R}_+; H)$.
8. Next apply `lem-resolvent-analytic-extension` using the hypothesis $s(A) < 0$.
9. It guarantees that the resolvent map $\lambda \mapsto R(\lambda, A) \in \mathcal{B}(H)$ extends holomorphically to the entire open half-plane $\Omega := \{\lambda \in \mathbb{C} : \operatorname{Re}\lambda > s(A)\}$.
10. Since $s(A) < 0$, the closed right half-plane $\overline{\mathbb{C}}_+ := \{\lambda \in \mathbb{C} : \operatorname{Re}\lambda \ge 0\}$ is contained in the open domain of holomorphy $\Omega$.
11. In particular, for every $x \in H$, the vector-valued function $\lambda \mapsto R(\lambda, A) x$ is holomorphic on an open neighborhood of $\overline{\mathbb{C}}_+$.
12. Let us examine the behavior of $R(\lambda, A)$ on vertical lines $\operatorname{Re}\lambda = \alpha$ for $0 \le \alpha \le \omega$.
13. On the line $\operatorname{Re}\lambda = \omega$, line 7 gives $\|R(\omega + i\tau, A)\| \le \int_0^\infty e^{-\omega t} M_1 e^{(\omega - \eta) t}\,\mathrm{d}t = M_1 / \eta < \infty$ uniformly in $\tau \in \mathbb{R}$.
14. Furthermore, for any fixed $x \in H$, applying vector-valued Plancherel on the line $\operatorname{Re}\lambda = \omega$ shows $\tau \mapsto R(\omega + i\tau, A) x$ belongs to $L^2(\mathbb{R}; H)$.
15. Now consider the resolvent identity connecting any point $\alpha + i\tau$ ($0 \le \alpha \le \omega$) to $\omega + i\tau$:
16. $R(\alpha + i\tau, A) = R(\omega + i\tau, A) + (\omega - \alpha) R(\alpha + i\tau, A) R(\omega + i\tau, A)$.
17. On every compact rectangle $[0, \omega] \times [-R, R] \subset \Omega$, holomorphy of $R(\cdot, A)$ guarantees continuity and hence boundedness of $\|R(\lambda, A)\|$.
18. Because $\overline{\mathbb{C}}_+$ sits strictly inside the open resolvent half-plane $\Omega = \{\operatorname{Re}\lambda > s(A)\}$ with positive distance $|s(A)| > 0$ from $\sigma(A)$, the resolvent norm $\|R(\lambda, A)\|$ remains bounded across $\overline{\mathbb{C}}_+$ by analytic continuation from $\operatorname{Re}\lambda \ge \omega$.
19. Setting $C := \sup_{\operatorname{Re}\lambda \ge 0} \|R(\lambda, A)\| < \infty$, line 16 gives $\|R(\alpha + i\tau, A) x\| \le (1 + \omega C) \|R(\omega + i\tau, A) x\|$ for all $\alpha \in [0, \omega]$ and $\tau \in \mathbb{R}$.
20. Therefore, for every $x \in H$, the holomorphic function $\lambda \mapsto R(\lambda, A) x$ satisfies both the uniform boundedness hypothesis on $\overline{\mathbb{C}}_+$ and uniform $L^2$-integrability along vertical lines $\operatorname{Re}\lambda = \alpha \in [0, \omega]$.
21. Invoke `lem-hilbert-plancherel-shift` for the generator $A$ and every vector $x \in H$.
22. Because $\lambda \mapsto R(\lambda, A)$ is holomorphic and uniformly bounded on $\{\operatorname{Re}\lambda \ge 0\}$ (steps 10 and 18-19), `lem-hilbert-plancherel-shift` implies that the orbit $t \mapsto T(t) x$ belongs to $L^2([0, \infty); H)$.
23. That is, for every $x \in H$, $\int_0^\infty \|T(t) x\|_H^2\,\mathrm{d}t < \infty$.
24. Let us verify that the convergence of this $L^2$-integral holds for ALL $x \in H$ without needing to restrict to $D(A)$.
25. Indeed, step 14 gave $\tau \mapsto R(\omega + i\tau, A) x \in L^2(\mathbb{R}; H)$ for EVERY $x \in H$ directly from $t \mapsto e^{-\omega t} T(t) x \in L^2(\mathbb{R}_+; H)$, and step 19 transferred this $L^2$-bound uniformly to $\alpha = 0$.
26. Next apply `lem-l2-exponential-decay` to the $C_0$-semigroup $(T(t))_{t \ge 0}$ on $H$.
27. Check the hypotheses of `lem-l2-exponential-decay`: $(T(t))_{t \ge 0}$ is a $C_0$-semigroup on a Hilbert (in particular Banach) space $H$, and step 23 establishes $\int_0^\infty \|T(t) x\|^2\,\mathrm{d}t < \infty$ for every $x \in H$.
28. Hence `lem-l2-exponential-decay` yields constants $M \ge 1$ and $\delta > 0$ such that $\|T(t)\| \le M e^{-\delta t}$ for all $t \ge 0$.
29. By `def-semigroup-bounds`, the growth bound $\omega_0(T) := \inf\{\gamma \in \mathbb{R} : \exists M_\gamma \ge 1,\; \|T(t)\| \le M_\gamma e^{\gamma t} \;\forall t \ge 0\}$ therefore satisfies $\omega_0(T) \le -\delta < 0$.
30. Let us also verify the scaling consequence for an arbitrary spectral bound $s(A) \in \mathbb{R}$: for any $\varepsilon > 0$, the rescaled semigroup $T_\varepsilon(t) := e^{-(s(A) + \varepsilon) t} T(t)$ has generator $A_\varepsilon := A - (s(A) + \varepsilon) I$.
31. Its spectral bound is $s(A_\varepsilon) = s(A) - (s(A) + \varepsilon) = -\varepsilon < 0$.
32. Applying step 29 to $T_\varepsilon$ yields $\omega_0(T_\varepsilon) = \omega_0(T) - s(A) - \varepsilon < 0$, so $\omega_0(T) < s(A) + \varepsilon$.
33. Letting $\varepsilon \downarrow 0$ and combining with the universal lower bound $s(A) \le \omega_0(T)$ (since $\{\operatorname{Re}\lambda > \omega_0(T)\} \subseteq \rho(A)$ by `lem-laplace-resolvent`) gives $\omega_0(T) = s(A)$.
34. In particular, $s(A) < 0$ implies $\omega_0(T) < 0$ for every $C_0$-semigroup on a complex Hilbert space $H$.
