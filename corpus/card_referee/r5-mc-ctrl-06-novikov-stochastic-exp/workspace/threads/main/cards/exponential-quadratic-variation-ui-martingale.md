+++
title = "Uniform integrability of the stochastic exponential from exponential quadratic variation"
kind = "claim"
deps = ["lem-nonneg-local-mart-supermart", "lem-lp-bounded-stopping-ui", "lem-supermart-constant-exp-ui"]
conventions = ["stoch_exp"]
+++

## Statement

Let $M = (M_t)_{t \ge 0}$ be a continuous local martingale with $M_0 = 0$ and quadratic variation $\langle M \rangle$. If $\mathbb{E}[\exp(\frac{1}{2} \langle M \rangle_\infty)] < \infty$, then the stochastic exponential $\mathcal{E}(M)_t = \exp(M_t - \frac{1}{2} \langle M \rangle_t)$ (`stoch_exp`) is a uniformly integrable martingale.

## Proof

1. Let $M = (M_t)_{t \ge 0}$ be a continuous local martingale starting at $M_0 = 0$ with quadratic variation $\langle M \rangle$, and let $Z_t := \mathcal{E}(M)_t = \exp(M_t - \frac{1}{2} \langle M \rangle_t)$ (`conventions.toml`, `stoch_exp`).
2. Assume $\mathbb{E}[\exp(\frac{1}{2} \langle M \rangle_\infty)] < \infty$, where $\langle M \rangle_\infty := \lim_{t \to \infty} \langle M \rangle_t \in [0, \infty]$ exists a.s. by monotonicity of $t \mapsto \langle M \rangle_t$ (and is a.s. finite by the expectation bound).
3. Because $Z = \mathcal{E}(M)$ is a strictly positive continuous local martingale with $Z_0 = 1$, `lem-nonneg-local-mart-supermart` implies $Z$ is a supermartingale with $\mathbb{E}[Z_\tau] \le 1$ for every stopping time $\tau$, and $Z_\infty := \lim_{t \to \infty} Z_t$ exists a.s. with $\mathbb{E}[Z_\infty] \le 1$.
4. By `lem-supermart-constant-exp-ui`, to prove that $Z = \mathcal{E}(M)$ is a uniformly integrable martingale, it suffices to show $\mathbb{E}[Z_\infty] = 1$ (since $\mathbb{E}[Z_\infty] \le 1$ already holds, it suffices to prove $\mathbb{E}[Z_\infty] \ge 1$).
5. Fix an arbitrary real parameter $a \in (0, 1)$, and consider the scaled continuous local martingale $a M$ with quadratic variation $\langle a M \rangle_t = a^2 \langle M \rangle_t$.
6. Its stochastic exponential is $Z^{(a)}_t := \mathcal{E}(a M)_t = \exp\!\left(a M_t - \frac{a^2}{2} \langle M \rangle_t\right)$, which is also a strictly positive continuous local martingale with $Z^{(a)}_0 = 1$.
7. By `lem-nonneg-local-mart-supermart`, $Z^{(a)}_\infty := \lim_{t \to \infty} Z^{(a)}_t$ exists a.s.
8. We first prove that $Z^{(a)}$ is a uniformly integrable martingale (so $\mathbb{E}[Z^{(a)}_\infty] = 1$) by bounding $\sup_{\tau \text{ finite}} \mathbb{E}[(Z^{(a)}_\tau)^r] < \infty$ for a suitable exponent $r > 1$.
9. Check the algebraic inequality for $a \in (0, 1)$: $a (2 - a) = 1 - (1 - a)^2 \in (0, 1)$, so $r := \frac{1}{a (2 - a)}$ satisfies $r > 1$.
10. Verify simultaneously that $r a = \frac{1}{2 - a} \in (\frac{1}{2}, 1)$ (because $0 < a < 1 \implies 1 < 2 - a < 2$).
11. Set the conjugate exponents $p := \frac{1}{r a} = 2 - a > 1$ and $q := \frac{p}{p - 1} = \frac{2 - a}{1 - a} > 1$.
12. Verify directly that $\frac{1}{p} + \frac{1}{q} = \frac{1}{2 - a} + \frac{1 - a}{2 - a} = 1$.
13. Compute the quadratic-variation coefficient $\frac{r a (1 - a)}{2} = \frac{1 - a}{2 (2 - a)}$ and multiply by $q = \frac{2 - a}{1 - a}$:
14. $q \cdot \frac{r a (1 - a)}{2} = \frac{2 - a}{1 - a} \cdot \frac{1 - a}{2 (2 - a)} = \frac{1}{2}$.
15. For any finite stopping time $\tau$, use the identity $a M_\tau - \frac{a^2}{2} \langle M \rangle_\tau = a(M_\tau - \frac{1}{2} \langle M \rangle_\tau) + \frac{a(1 - a)}{2} \langle M \rangle_\tau$:
16. Exponentiating and raising to the power $r > 1$ expresses $(Z^{(a)}_\tau)^r$ as a product of two nonnegative factors:
17. $(Z^{(a)}_\tau)^r = \mathcal{E}(M)_\tau^{r a} \cdot \exp\!\left(\frac{r a (1 - a)}{2} \langle M \rangle_\tau\right) = Z_\tau^{1 / p} \cdot \exp\!\left(\frac{1 - a}{2(2 - a)} \langle M \rangle_\tau\right)$.
18. Notice that raising the second factor to the power $q$ produces $\exp(\frac{1}{2} \langle M \rangle_\tau)$ by step 14.
19. Raising the first factor to the power $p$ produces $Z_\tau$.
20. Apply Hölder's inequality with conjugate exponents $(p, q)$ to step 17:
21. $\mathbb{E}[(Z^{(a)}_\tau)^r] \le \big(\mathbb{E}[Z_\tau]\big)^{1 / p} \cdot \left(\mathbb{E}\!\left[\exp\!\left(\frac{1}{2} \langle M \rangle_\tau\right)\right]\right)^{1 / q}$.
22. By step 3, $\mathbb{E}[Z_\tau] \le 1$, and by monotonicity $\langle M \rangle_\tau \le \langle M \rangle_\infty$, we obtain:
23. $\sup_{\tau \text{ finite}} \mathbb{E}[(Z^{(a)}_\tau)^r] \le \left(\mathbb{E}\!\left[\exp\!\left(\frac{1}{2} \langle M \rangle_\infty\right)\right]\right)^{1 / q} < \infty$ (by step 2).
24. Invoke `lem-lp-bounded-stopping-ui` on the continuous local martingale $Z^{(a)}$ with exponent $r > 1$ (step 9) and bound step 23:
25. It concludes that $Z^{(a)}$ is a uniformly integrable martingale and satisfies $\mathbb{E}[Z^{(a)}_\infty] = \mathbb{E}[Z^{(a)}_0] = 1$.
26. Next relate $Z^{(a)}_\infty$ directly to $Z_\infty$ and $\exp(\frac{1}{2} \langle M \rangle_\infty)$.
27. Because $Z_t > 0$ and $\langle M \rangle_\infty < \infty$ a.s., check the identity $Z^{(a)}_t = Z_t^a \cdot \exp\!\left(\frac{a(1 - a)}{2} \langle M \rangle_t\right)$ for all $t \ge 0$.
28. Indeed, $a(M_t - \frac{1}{2} \langle M \rangle_t) + \frac{a(1 - a)}{2} \langle M \rangle_t = a M_t - \frac{a^2}{2} \langle M \rangle_t$.
29. Letting $t \to \infty$ a.s. (using continuity of $u \mapsto u^a$ on $[0, \infty)$ and a.s. finiteness of $\langle M \rangle_\infty$) yields:
30. $Z^{(a)}_\infty = Z_\infty^a \cdot \exp\!\left(\frac{a(1 - a)}{2} \langle M \rangle_\infty\right)$ almost surely.
31. Apply Hölder's inequality to step 30 with conjugate exponents $p_1 := \frac{1}{a} > 1$ and $q_1 := \frac{1}{1 - a} > 1$ ($\frac{1}{p_1} + \frac{1}{q_1} = a + (1 - a) = 1$):
32. $1 = \mathbb{E}[Z^{(a)}_\infty] \le \big(\mathbb{E}[Z_\infty]\big)^a \cdot \left(\mathbb{E}\!\left[\exp\!\left(\frac{a}{2} \langle M \rangle_\infty\right)\right]\right)^{1 - a}$.
33. Since $a \in (0, 1)$ and $\langle M \rangle_\infty \ge 0$, we have $\exp(\frac{a}{2} \langle M \rangle_\infty) \le \exp(\frac{1}{2} \langle M \rangle_\infty)$ a.s., so:
34. $1 \le \big(\mathbb{E}[Z_\infty]\big)^a \cdot \left(\mathbb{E}\!\left[\exp\!\left(\frac{1}{2} \langle M \rangle_\infty\right)\right]\right)^{1 - a}$ for every $a \in (0, 1)$.
35. Notice that $C := \mathbb{E}[\exp(\frac{1}{2} \langle M \rangle_\infty)] \in [1, \infty)$ is a finite positive constant (step 2), so $C^{1 - a} \to 1$ as $a \uparrow 1$.
36. Also $\mathbb{E}[Z_\infty]$ cannot equal $0$, since $0^a \cdot C^{1 - a} = 0 < 1$ would contradict step 34; hence $\mathbb{E}[Z_\infty] > 0$ and $(\mathbb{E}[Z_\infty])^a \to \mathbb{E}[Z_\infty]$ as $a \uparrow 1$.
37. Taking the limit $a \uparrow 1$ in step 34 therefore gives $1 \le \mathbb{E}[Z_\infty]$.
38. Combining $\mathbb{E}[Z_\infty] \ge 1$ with $\mathbb{E}[Z_\infty] \le 1$ (step 3) gives $\mathbb{E}[Z_\infty] = 1 = \mathbb{E}[Z_0]$.
39. By `lem-supermart-constant-exp-ui` (step 4), $Z = \mathcal{E}(M)$ is a uniformly integrable martingale, completing the proof.
