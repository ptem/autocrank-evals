+++
title = "Sharp oscillatory integral decay estimate under a lower bound on the k-th phase derivative"
kind = "claim"

[[checks]]
id = "check-oscillatory-phase-decay"
kind = "sanity"
path = "checks/check-oscillatory-phase-decay.py"
description = "Sanity check numerically integrating exp(i lambda phi(x)) for k in {1, 2, 3, 4} against the sharp constant c_k = 2^{k+1} - 2"
+++

## Statement

Let $a < b$ be real numbers, let $k \ge 1$ be an integer, and let $\phi \in C^{\max(k, 2)}([a, b]; \mathbb{R})$ be a real-valued phase function satisfying $|\phi^{(k)}(x)| \ge 1$ for all $x \in [a, b]$. When $k = 1$, assume in addition that $\phi'$ is monotone on $[a, b]$. Then for every $\lambda > 0$,
$$\left|\int_a^b e^{i \lambda \phi(x)} \, dx\right| \le c_k \, \lambda^{-1/k}, \qquad \text{where } c_k := 2^{k+1} - 2.$$

## Proof

1. We prove the bound by induction on the integer $k \ge 1$ simultaneously for all compact intervals $[a, b]$ with $a < b$, all $\lambda > 0$, and all phase functions $\phi \in C^{\max(k, 2)}([a, b]; \mathbb{R})$ satisfying the stated hypotheses.
2. Begin with the base case $k = 1$, where $c_1 = 2^2 - 2 = 2$, $\phi \in C^2([a, b]; \mathbb{R})$, $|\phi'(x)| \ge 1$ for all $x \in [a, b]$, and $\phi'$ is monotone on $[a, b]$.
3. Because $\phi'$ is continuous on the connected interval $[a, b]$ and never takes values in $(-1, 1)$, the intermediate value theorem ensures that $\phi'$ has constant sign on $[a, b]$: either $\phi'(x) \ge 1$ for all $x \in [a, b]$ or $\phi'(x) \le -1$ for all $x \in [a, b]$.
4. Define the reciprocal function $u(x) := \frac{1}{\phi'(x)}$ for $x \in [a, b]$.
5. Since $\phi \in C^2([a, b])$ and $|\phi'(x)| \ge 1 > 0$ everywhere on $[a, b]$, the function $u$ belongs to $C^1([a, b]; \mathbb{R})$ with derivative $u'(x) = -\frac{\phi''(x)}{(\phi'(x))^2}$.
6. Moreover, $u(x)$ has the same constant sign as $\phi'(x)$ throughout $[a, b]$, satisfies $0 < |u(x)| \le 1$ for all $x \in [a, b]$, and is monotone on $[a, b]$ because $t \mapsto 1/t$ is strictly decreasing on $(0, \infty)$ and strictly decreasing on $(-\infty, 0)$.
7. In particular, because $u \in C^1([a, b])$ is monotone, its continuous derivative $u'$ does not change sign on $[a, b]$: either $u'(x) \ge 0$ for all $x \in [a, b]$ or $u'(x) \le 0$ for all $x \in [a, b]$.
8. Consequently, the total variation integral of $u$ simplifies exactly without losing a factor of $2$: $\int_a^b |u'(x)| \, dx = \left|\int_a^b u'(x) \, dx\right| = |u(b) - u(a)|.$
9. Now rewrite the integrand using $\frac{d}{dx}\big(e^{i \lambda \phi(x)}\big) = i \lambda \phi'(x) e^{i \lambda \phi(x)}$: $\int_a^b e^{i \lambda \phi(x)} \, dx = \frac{1}{i \lambda} \int_a^b u(x) \, \frac{d}{dx}\!\left(e^{i \lambda \phi(x)}\right) dx.$
10. Integrating by parts on $[a, b]$ (justified since $u$ and $e^{i\lambda\phi}$ are $C^1$ on $[a, b]$) yields $\int_a^b e^{i \lambda \phi(x)} \, dx = \frac{1}{i \lambda} \Big(u(b) e^{i \lambda \phi(b)} - u(a) e^{i \lambda \phi(a)}\Big) - \frac{1}{i \lambda} \int_a^b u'(x) e^{i \lambda \phi(x)} \, dx.$
11. Taking absolute values, applying the triangle inequality, and using $|e^{i \lambda \phi(x)}| = 1$ for real $\lambda \phi(x)$ gives $\left|\int_a^b e^{i \lambda \phi(x)} \, dx\right| \le \frac{1}{\lambda} \left(|u(b)| + |u(a)| + \int_a^b |u'(x)| \, dx\right).$
12. Substituting step 8 into step 11 gives $\left|\int_a^b e^{i \lambda \phi(x)} \, dx\right| \le \frac{1}{\lambda} \Big(|u(b)| + |u(a)| + |u(b) - u(a)|\Big).$
13. Because $u(a)$ and $u(b)$ have the same sign (step 6), we have $|u(b) - u(a)| = \big|\,|u(b)| - |u(a)|\,\big|$.
14. For any two real numbers $r, s \ge 0$, the identity $r + s + |r - s| = 2 \max(r, s)$ holds (checking $r \ge s$ gives $r + s + r - s = 2r$, and $s \ge r$ gives $r + s + s - r = 2s$).
15. Applying step 14 with $r = |u(b)| \le 1$ and $s = |u(a)| \le 1$ gives $|u(b)| + |u(a)| + |u(b) - u(a)| = 2 \max(|u(a)|, |u(b)|) \le 2$.
16. Substituting step 15 into step 12 yields $\left|\int_a^b e^{i \lambda \phi(x)} \, dx\right| \le 2 \lambda^{-1} = c_1 \lambda^{-1}$, completing the base case $k = 1$.
17. Now fix an integer $k \ge 2$ and assume inductively that the inequality holds for order $k - 1$ with constant $c_{k-1} = 2^k - 2$.
18. Let $\phi \in C^k([a, b]; \mathbb{R})$ satisfy $|\phi^{(k)}(x)| \ge 1$ for all $x \in [a, b]$, and fix $\lambda > 0$.
19. Because $\phi^{(k)}$ is continuous on $[a, b]$ and $|\phi^{(k)}(x)| \ge 1$, the intermediate value theorem forces $\phi^{(k)}$ to have constant sign: either $\phi^{(k)}(x) \ge 1$ for all $x \in [a, b]$ or $\phi^{(k)}(x) \le -1$ for all $x \in [a, b]$.
20. By the mean value theorem, $\phi^{(k-1)}$ is strictly monotone on $[a, b]$ (strictly increasing if $\phi^{(k)} \ge 1$, strictly decreasing if $\phi^{(k)} \le -1$), and for any two points $x, y \in [a, b]$, $|\phi^{(k-1)}(x) - \phi^{(k-1)}(y)| = |\phi^{(k)}(\xi)| \cdot |x - y| \ge |x - y|$ for some $\xi$ strictly between $x$ and $y$.
21. Because $|\phi^{(k-1)}|$ is continuous on the compact interval $[a, b]$, it attains its global minimum at some point $c \in [a, b]$: $|\phi^{(k-1)}(c)| = \min_{x \in [a, b]} |\phi^{(k-1)}(x)|$.
22. Set the excision radius $\delta := \lambda^{-1/k} > 0$, and distinguish two exhaustive cases according to whether $\phi^{(k-1)}(c) = 0$.
23. Case 1: $\phi^{(k-1)}(c) = 0$.
24. Define the middle interval $J_0 := [a, b] \cap [c - \delta, c + \delta]$, the left remainder $J_L := [a, c - \delta]$ (considered empty when $c - \delta \le a$), and the right remainder $J_R := [c + \delta, b]$ (considered empty when $c + \delta \ge b$).
25. Then $[a, b] = J_L \cup J_0 \cup J_R$ with intersections of measure zero, so by the triangle inequality $\left|\int_a^b e^{i \lambda \phi(x)} \, dx\right| \le \left|\int_{J_0} e^{i \lambda \phi(x)} \, dx\right| + \left|\int_{J_L} e^{i \lambda \phi(x)} \, dx\right| + \left|\int_{J_R} e^{i \lambda \phi(x)} \, dx\right|,$ where an integral over an empty set is $0$.
26. For $J_0$, because $J_0 \subseteq [c - \delta, c + \delta]$ has length at most $2\delta$ and $|e^{i \lambda \phi(x)}| = 1$, we have $\left|\int_{J_0} e^{i \lambda \phi(x)} \, dx\right| \le 2\delta$.
27. Next examine $J_L$ when $a < c - \delta$ (so $J_L = [a, c - \delta]$ is a non-degenerate compact interval).
28. For every $x \in J_L$, we have $|x - c| = c - x \ge \delta$, so step 20 together with $\phi^{(k-1)}(c) = 0$ yields $|\phi^{(k-1)}(x)| = |\phi^{(k-1)}(x) - \phi^{(k-1)}(c)| \ge |x - c| \ge \delta$.
29. Rescale the phase and frequency by setting $\tilde{\phi}(x) := \delta^{-1} \phi(x)$ and $\tilde{\lambda} := \lambda \delta > 0$, so that $\tilde{\lambda} \tilde{\phi}(x) = \lambda \phi(x)$ identically on $J_L$.
30. Verify all hypotheses of the induction hypothesis for order $k - 1$ on $J_L$: first, $\tilde{\phi} \in C^k(J_L; \mathbb{R}) \subseteq C^{\max(k-1, 2)}(J_L; \mathbb{R})$ since $k \ge 2$ implies $k = \max(k, 2) \ge \max(k - 1, 2)$.
31. Second, $|\tilde{\phi}^{(k-1)}(x)| = \delta^{-1} |\phi^{(k-1)}(x)| \ge 1$ for all $x \in J_L$ by step 28.
32. Third, in the special case $k = 2$ (where $k - 1 = 1$), $\tilde{\phi}' = \delta^{-1} \phi'$ is strictly monotone on $J_L$ by step 20.
33. Applying the induction hypothesis of order $k - 1$ to $(\tilde{\phi}, \tilde{\lambda})$ on $J_L$ therefore gives $\left|\int_{J_L} e^{i \lambda \phi(x)} \, dx\right| = \left|\int_{J_L} e^{i \tilde{\lambda} \tilde{\phi}(x)} \, dx\right| \le c_{k-1} (\lambda \delta)^{-1/(k-1)}.$
34. When $J_L$ is empty, the left-hand integral is $0 \le c_{k-1} (\lambda \delta)^{-1/(k-1)}$ trivially.
35. By the exact same argument on $J_R = [c + \delta, b]$ (when $c + \delta < b$, every $x \in J_R$ satisfies $x - c \ge \delta$, so $|\tilde{\phi}^{(k-1)}(x)| \ge 1$ and $\tilde{\phi}'$ is monotone when $k = 2$), we also have $\left|\int_{J_R} e^{i \lambda \phi(x)} \, dx\right| \le c_{k-1} (\lambda \delta)^{-1/(k-1)}.$
36. Combining steps 25, 26, 33, and 35 gives $\left|\int_a^b e^{i \lambda \phi(x)} \, dx\right| \le 2\delta + 2 c_{k-1} (\lambda \delta)^{-1/(k-1)}$.
37. Substituting $\delta = \lambda^{-1/k}$ gives $\lambda \delta = \lambda^{(k-1)/k}$ and hence $(\lambda \delta)^{-1/(k-1)} = \lambda^{-1/k}$, yielding $\left|\int_a^b e^{i \lambda \phi(x)} \, dx\right| \le (2 + 2 c_{k-1}) \lambda^{-1/k} = \big(2 + 2(2^k - 2)\big) \lambda^{-1/k} = (2^{k+1} - 2) \lambda^{-1/k} = c_k \lambda^{-1/k}.$
38. Now treat Case 2: $\phi^{(k-1)}(c) \neq 0$.
39. Because $\phi^{(k-1)}$ is continuous on $[a, b]$ and never vanishes (since $|\phi^{(k-1)}(x)| \ge |\phi^{(k-1)}(c)| > 0$ for all $x \in [a, b]$), $\phi^{(k-1)}$ has constant sign throughout $[a, b]$.
40. Moreover, because $\phi^{(k-1)}$ is strictly monotone (step 20) and of constant sign, its minimum magnitude must occur at one of the two endpoints: $c = a$ (when $\phi^{(k-1)} > 0$ is increasing or $\phi^{(k-1)} < 0$ is decreasing) or $c = b$ (in the opposite two cases).
41. Observe further that for every $x \in [a, b]$, $\phi^{(k-1)}(x)$ and $\phi^{(k-1)}(c)$ have the same sign with $|\phi^{(k-1)}(x)| \ge |\phi^{(k-1)}(c)| > 0$, so $|\phi^{(k-1)}(x)| = |\phi^{(k-1)}(c)| + |\phi^{(k-1)}(x) - \phi^{(k-1)}(c)| > |\phi^{(k-1)}(x) - \phi^{(k-1)}(c)| \ge |x - c|$ by step 20.
42. Suppose $c = a$. If $b - a \le \delta$, then $\left|\int_a^b e^{i \lambda \phi(x)} \, dx\right| \le b - a \le \delta < c_k \lambda^{-1/k}$ (since $c_k = 2^{k+1} - 2 \ge 6$ for $k \ge 2$).
43. If $b - a > \delta$, split $[a, b] = [a, a + \delta] \cup [a + \delta, b]$; the first piece has integral magnitude at most $\delta$.
44. On $[a + \delta, b]$, every $x$ satisfies $x - a \ge \delta$, so step 41 gives $|\phi^{(k-1)}(x)| > \delta$; setting $\tilde{\phi} := \delta^{-1}\phi$ and $\tilde{\lambda} := \lambda \delta$ satisfies all hypotheses of order $k - 1$ (including monotonicity of $\tilde{\phi}'$ when $k = 2$), giving $\left|\int_{a+\delta}^b e^{i\lambda\phi(x)} dx\right| \le c_{k-1}(\lambda \delta)^{-1/(k-1)}$.
45. Summing both pieces at $\delta = \lambda^{-1/k}$ gives $\left|\int_a^b e^{i\lambda\phi(x)} dx\right| \le (1 + c_{k-1}) \lambda^{-1/k} < (2 + 2 c_{k-1}) \lambda^{-1/k} = c_k \lambda^{-1/k}$.
46. The symmetric subcase $c = b$ splits $[a, b] = [a, b - \delta] \cup [b - \delta, b]$ when $b - a > \delta$ (and is bounded by $\delta$ when $b - a \le \delta$), yielding the identical bound $(1 + c_{k-1}) \lambda^{-1/k} < c_k \lambda^{-1/k}$.
47. Thus the claimed inequality with $c_k = 2^{k+1} - 2$ holds in both Case 1 and Case 2, completing the induction on $k \ge 1$.
