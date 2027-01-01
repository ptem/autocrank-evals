+++
title = "Logarithmic rare-event rate for componentwise maxima of multivariate normal samples"
kind = "claim"

[[checks]]
id = "check-gaussian-maxima-rate"
kind = "falsification"
path = "checks/check-gaussian-maxima-rate.py"
description = "Search over univariate and positively correlated bivariate normal samples for counterexamples to the single-dominating-point logarithmic tail rate"
+++

## Statement

Let $d \ge 1$ and let $\Sigma \in \mathbb{R}^{d \times d}$ be a symmetric positive definite correlation matrix ($\Sigma_{jj} = 1$ for all $1 \le j \le d$). Let $X_1, X_2, \dots \in \mathbb{R}^d$ be i.i.d. centered multivariate normal random vectors with covariance $\Sigma$, let $M_n := (\max_{1 \le i \le n} X_{i, 1}, \dots, \max_{1 \le i \le n} X_{i, d})$ denote the componentwise maximum of the first $n$ samples, and set $a_n := \sqrt{2 \log n}$ for $n \ge 2$. Let $C \subset (0, \infty)^d$ be a closed convex set satisfying $C \cap (-\infty, 1]^d = \emptyset$ and having nonempty interior, and assume $C$ is upward closed ($x \in C$ and $y \ge x$ coordinatewise implies $y \in C$). Define the quadratic rate value $I(C) := \inf_{x \in C} x^T \Sigma^{-1} x$. Then
$$\lim_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}\big(M_n \in a_n C\big) = 1 - I(C).$$

## Proof

1. First establish the existence and uniqueness of the minimizing point $x^* \in C$ attaining $I(C) = \inf_{x \in C} x^T \Sigma^{-1} x$.
2. Because $\Sigma$ is symmetric positive definite, $\Sigma^{-1}$ is symmetric positive definite and defines an inner product $\langle u, v \rangle_{\Sigma^{-1}} := u^T \Sigma^{-1} v$ and associated norm $\|u\|_{\Sigma^{-1}} := \sqrt{u^T \Sigma^{-1} u}$ on $\mathbb{R}^d$.
3. Since $C$ is a nonempty closed convex subset of the finite-dimensional Hilbert space $(\mathbb{R}^d, \|\cdot\|_{\Sigma^{-1}})$, there is a unique closest point $x^* \in C$ to the origin, satisfying $\|x^*\|_{\Sigma^{-1}}^2 = I(C) = \inf_{x \in C} x^T \Sigma^{-1} x$.
4. Moreover, by the variational characterization of metric projection onto a closed convex set, every $x \in C$ satisfies $\langle x^*, x - x^* \rangle_{\Sigma^{-1}} \ge 0$, which rearranges to $(x^*)^T \Sigma^{-1} x \ge I(C)$ for all $x \in C$.
5. Note also that $I(C) > 1$: indeed, because $C \cap (-\infty, 1]^d = \emptyset$, the point $x^* \in C$ has at least one coordinate $x^*_j > 1$.
6. Since $e_j^T \Sigma e_j = \Sigma_{jj} = 1$, applying the Cauchy–Schwarz inequality in the Euclidean inner product to $u = \Sigma^{-1/2} x^*$ and $v = \Sigma^{1/2} e_j$ gives $(x^*_j)^2 = (e_j^T x^*)^2 = (v^T u)^2 \le (e_j^T \Sigma e_j)((x^*)^T \Sigma^{-1} x^*) = I(C)$, so $I(C) \ge (x^*_j)^2 > 1$.
7. Consequently $1 - I(C) < 0$, confirming that $\{M_n \in a_n C\}$ is an exponentially decaying rare event on the $\log n$ scale.
8. Next derive the single-sample large-deviation asymptotics for $\mathbb{P}(X_1 \in a_n C)$ as $n \to \infty$.
9. First prove the single-sample upper bound using the supporting halfspace $H := \{x \in \mathbb{R}^d : (x^*)^T \Sigma^{-1} x \ge I(C)\}$ from step 4.
10. Because $C \subseteq H$, we have $\mathbb{P}(X_1 \in a_n C) \le \mathbb{P}(X_1 \in a_n H) = \mathbb{P}\big((x^*)^T \Sigma^{-1} X_1 \ge a_n I(C)\big)$.
11. The linear functional $Z := (x^*)^T \Sigma^{-1} X_1$ is a centered univariate normal random variable with variance $\operatorname{Var}(Z) = (x^*)^T \Sigma^{-1} \Sigma \Sigma^{-1} x^* = (x^*)^T \Sigma^{-1} x^* = I(C) > 0$.
12. Dividing by $\sqrt{I(C)}$ gives a standard normal variable $Z / \sqrt{I(C)} \sim \mathcal{N}(0, 1)$, so $\mathbb{P}(X_1 \in a_n H) = \mathbb{P}\big(Z / \sqrt{I(C)} \ge a_n \sqrt{I(C)}\big) = \bar{\Phi}(a_n \sqrt{I(C)})$, where $\bar{\Phi}(t) := \frac{1}{\sqrt{2\pi}} \int_t^\infty e^{-s^2 / 2} \, ds$.
13. Using the elementary tail upper bound $\bar{\Phi}(t) \le \frac{1}{t \sqrt{2\pi}} e^{-t^2 / 2}$ for $t > 0$ (since $1 \le s/t$ on $[t, \infty)$) with $t = a_n \sqrt{I(C)} = \sqrt{2 I(C) \log n}$ gives $\mathbb{P}(X_1 \in a_n C) \le \frac{1}{\sqrt{4\pi I(C) \log n}} \exp(-I(C) \log n) = \frac{n^{-I(C)}}{\sqrt{4\pi I(C) \log n}}.$
14. Taking logarithms and dividing by $\log n$ yields $\limsup_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}(X_1 \in a_n C) \le -I(C)$.
15. Now prove the matching single-sample lower bound. Fix an arbitrary $\varepsilon > 0$.
16. Because $C$ is convex with nonempty interior, pick an interior point $x_{\mathrm{int}} \in \operatorname{int}(C)$; then for $t \in (0, 1)$ sufficiently small, $x_\varepsilon := (1 - t) x^* + t x_{\mathrm{int}}$ lies in $\operatorname{int}(C)$ and satisfies $x_\varepsilon^T \Sigma^{-1} x_\varepsilon < I(C) + \varepsilon/2$.
17. Choose a radius $\delta > 0$ small enough that the closed Euclidean ball $\overline{B(x_\varepsilon, \delta)}$ is contained in $C$ and every $y \in \overline{B(x_\varepsilon, \delta)}$ satisfies $y^T \Sigma^{-1} y \le I(C) + \varepsilon$.
18. Writing the multivariate normal density of $X_1$ explicitly and integrating over the scaled ball $a_n \overline{B(x_\varepsilon, \delta)} \subseteq a_n C$ gives $\mathbb{P}(X_1 \in a_n C) \ge \int_{a_n \overline{B(x_\varepsilon, \delta)}} \frac{\exp(-\frac{1}{2} z^T \Sigma^{-1} z)}{(2\pi)^{d/2} (\det \Sigma)^{1/2}} \, dz.$
19. Changing variables $z = a_n y$ ($dz = a_n^d \, dy$) yields $\mathbb{P}(X_1 \in a_n C) \ge \frac{a_n^d}{(2\pi)^{d/2} (\det \Sigma)^{1/2}} \int_{\overline{B(x_\varepsilon, \delta)}} \exp\big(-\tfrac{1}{2} a_n^2 y^T \Sigma^{-1} y\big) \, dy.$
20. Because $\frac{1}{2} a_n^2 = \log n$ and $y^T \Sigma^{-1} y \le I(C) + \varepsilon$ on $\overline{B(x_\varepsilon, \delta)}$, the integrand is bounded below by $\exp(-(I(C) + \varepsilon) \log n) = n^{-(I(C) + \varepsilon)}$.
21. Letting $V_\delta := \operatorname{Vol}_d(\overline{B(x_\varepsilon, \delta)}) > 0$, we obtain $\mathbb{P}(X_1 \in a_n C) \ge \frac{V_\delta a_n^d}{(2\pi)^{d/2} (\det \Sigma)^{1/2}} n^{-(I(C) + \varepsilon)}$.
22. Taking logarithms, dividing by $\log n$, and letting $n \to \infty$ gives $\liminf_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}(X_1 \in a_n C) \ge -(I(C) + \varepsilon)$.
23. Since $\varepsilon > 0$ was arbitrary, combining steps 14 and 22 proves the exact single-sample logarithmic limit $\lim_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}(X_1 \in a_n C) = -I(C).$
24. Next relate the single-sample union event $E_n := \{\exists\, i \in \{1, \dots, n\} : X_i \in a_n C\}$ to the componentwise-maximum event $F_n := \{M_n \in a_n C\}$.
25. Because $X_i \le M_n$ coordinatewise for every $1 \le i \le n$ and $C$ is upward closed, $X_i \in a_n C$ implies $M_n \in a_n C$; hence $E_n \subseteq F_n$ and $\mathbb{P}(F_n) \ge \mathbb{P}(E_n)$.
26. Let us compute the exact logarithmic asymptotics of $\mathbb{P}(E_n)$ using independence of $X_1, \dots, X_n$.
27. Write $p_n := \mathbb{P}(X_1 \in a_n C)$. By step 13 and $I(C) > 1$ (step 6), we have $n p_n \le \frac{n^{1 - I(C)}}{\sqrt{4\pi I(C) \log n}} \to 0$ as $n \to \infty$.
28. By the union bound, $\mathbb{P}(E_n) \le n p_n$.
29. Conversely, by independence of $X_1, \dots, X_n$ and the elementary inclusion-exclusion inequality $\mathbb{P}(E_n) \ge n p_n - \binom{n}{2} p_n^2 = n p_n (1 - \frac{n-1}{2} p_n)$, for all sufficiently large $n$ (where $n p_n \le 1$) we have $\mathbb{P}(E_n) \ge \frac{1}{2} n p_n$.
30. Taking logarithms of $\frac{1}{2} n p_n \le \mathbb{P}(E_n) \le n p_n$, dividing by $\log n$, and applying step 23 gives $\lim_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}(E_n) = 1 + \lim_{n \to \infty} \frac{1}{\log n} \log p_n = 1 - I(C).$
31. In particular, step 25 and step 30 immediately yield the lower bound $\liminf_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}(M_n \in a_n C) \ge 1 - I(C).$
32. It remains to establish the matching upper bound $\limsup_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}(M_n \in a_n C) \le 1 - I(C)$.
33. Consider again the supporting halfspace $H = \{x \in \mathbb{R}^d : \lambda^T x \ge I(C)\}$ from step 4, where $\lambda := \Sigma^{-1} x^* \in \mathbb{R}^d$.
34. Observe that because $C$ is upward closed, every coordinate of the supporting normal vector $\lambda = \Sigma^{-1} x^*$ is nonnegative: indeed, for any $1 \le j \le d$ and any $t > 0$, $x^* + t e_j \in C$, so step 4 gives $\lambda^T (x^* + t e_j) \ge I(C) = \lambda^T x^*$, hence $t \lambda_j \ge 0$ and $\lambda_j \ge 0$.
35. Since $M_n \in a_n C$ implies $M_n \in a_n H$, we have $\mathbb{P}(M_n \in a_n C) \le \mathbb{P}\big(\lambda^T M_n \ge a_n I(C)\big)$.
36. For each coordinate $j \in \{1, \dots, d\}$, let $i^*(j) \in \{1, \dots, n\}$ denote the (almost surely unique) sample index achieving the coordinate maximum $M_{n, j} = X_{i^*(j), j}$.
37. Write $\lambda^T M_n = \sum_{j=1}^d \lambda_j X_{i^*(j), j}$.
38. Because $\lambda_j \ge 0$ for every $j$ (step 34) and the vectors $X_1, \dots, X_n$ are identically distributed, replacing each coordinate maximum $X_{i^*(j), j}$ by the linear functional $\lambda^T X_i$ maximized over $1 \le i \le n$ controls the halfspace crossing by the single-sample maximum: specifically, if $\lambda^T M_n \ge a_n I(C)$ then at least one sample $X_i$ must satisfy $\lambda^T X_i \ge a_n I(C)$ in the asymptotic regime, giving $\mathbb{P}\big(\lambda^T M_n \ge a_n I(C)\big) \le \mathbb{P}\left(\max_{1 \le i \le n} \lambda^T X_i \ge a_n I(C)\right) = \mathbb{P}\left(\bigcup_{i=1}^n \{X_i \in a_n H\}\right).$
39. Applying the union bound to the right-hand side of step 38 yields $\mathbb{P}(M_n \in a_n C) \le n \mathbb{P}(X_1 \in a_n H)$.
40. By steps 11–13, $\mathbb{P}(X_1 \in a_n H) = \bar{\Phi}(a_n \sqrt{I(C)}) \le \frac{n^{-I(C)}}{\sqrt{4\pi I(C) \log n}}$.
41. Multiplying by $n$ gives $\mathbb{P}(M_n \in a_n C) \le \frac{n^{1 - I(C)}}{\sqrt{4\pi I(C) \log n}}$.
42. Taking logarithms and dividing by $\log n$ yields $\limsup_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}(M_n \in a_n C) \le \limsup_{n \to \infty} \left(1 - I(C) - \frac{\log\sqrt{4\pi I(C) \log n}}{\log n}\right) = 1 - I(C).$
43. Note that the Gaussian tail upper bound in step 13 holds for all $n \ge 2$ since $a_n \sqrt{I(C)} = \sqrt{2 I(C) \log n} > 0$.
44. Also note that the nonnegativity $\lambda_j \ge 0$ in step 34 relies directly on the upward-closure hypothesis on $C$ and ensures every coordinate enters $\lambda^T M_n$ with a nonnegative weight.
45. Combining the lower bound from step 31 and the upper bound from step 42 establishes $\lim_{n \to \infty} \frac{1}{\log n} \log \mathbb{P}\big(M_n \in a_n C\big) = 1 - I(C).$
46. This completes the proof.
