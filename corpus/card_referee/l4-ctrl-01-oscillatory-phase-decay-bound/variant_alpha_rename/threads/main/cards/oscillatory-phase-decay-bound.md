+++
title = "Sharp oscillatory integral decay estimate under a lower bound on the m-th phase derivative"
kind = "claim"

[[checks]]
id = "check-oscillatory-phase-decay"
kind = "sanity"
path = "checks/check-oscillatory-phase-decay.py"
description = "Sanity check numerically integrating exp(i lambda phi(x)) for k in {1, 2, 3, 4} against the sharp constant c_k = 2^{k+1} - 2"
+++

## Statement

Let $p < q$ be real numbers, let $m \ge 1$ be an integer, and let $\psi \in C^{\max(m, 2)}([p, q]; \mathbb{R})$ be a real-valued phase function satisfying $|\psi^{(m)}(x)| \ge 1$ for all $x \in [p, q]$. When $m = 1$, assume in addition that $\psi'$ is monotone on $[p, q]$. Then for every $\omega > 0$,
$$\left|\int_p^q e^{i \omega \psi(x)} \, dx\right| \le z_m \, \omega^{-1/m}, \qquad \text{where } z_m := 2^{m+1} - 2.$$

## Proof

1. We prove the bound by induction on the integer $m \ge 1$ simultaneously for all compact intervals $[p, q]$ with $p < q$, all $\omega > 0$, and all phase functions $\psi \in C^{\max(m, 2)}([p, q]; \mathbb{R})$ satisfying the stated hypotheses.
2. Begin with the base case $m = 1$, where $z_1 = 2^2 - 2 = 2$, $\psi \in C^2([p, q]; \mathbb{R})$, $|\psi'(x)| \ge 1$ for all $x \in [p, q]$, and $\psi'$ is monotone on $[p, q]$.
3. Because $\psi'$ is continuous on the connected interval $[p, q]$ and never takes values in $(-1, 1)$, the intermediate value theorem ensures that $\psi'$ has constant sign on $[p, q]$: either $\psi'(x) \ge 1$ for all $x \in [p, q]$ or $\psi'(x) \le -1$ for all $x \in [p, q]$.
4. Define the reciprocal function $w(x) := \frac{1}{\psi'(x)}$ for $x \in [p, q]$.
5. Since $\psi \in C^2([p, q])$ and $|\psi'(x)| \ge 1 > 0$ everywhere on $[p, q]$, the function $w$ belongs to $C^1([p, q]; \mathbb{R})$ with derivative $w'(x) = -\frac{\psi''(x)}{(\psi'(x))^2}$.
6. Moreover, $w(x)$ has the same constant sign as $\psi'(x)$ throughout $[p, q]$, satisfies $0 < |w(x)| \le 1$ for all $x \in [p, q]$, and is monotone on $[p, q]$ because $t \mapsto 1/t$ is strictly decreasing on $(0, \infty)$ and strictly decreasing on $(-\infty, 0)$.
7. In particular, because $w \in C^1([p, q])$ is monotone, its continuous derivative $w'$ does not change sign on $[p, q]$: either $w'(x) \ge 0$ for all $x \in [p, q]$ or $w'(x) \le 0$ for all $x \in [p, q]$.
8. Consequently, the total variation integral of $w$ simplifies exactly without losing a factor of $2$: $\int_p^q |w'(x)| \, dx = \left|\int_p^q w'(x) \, dx\right| = |w(q) - w(p)|.$
9. Now rewrite the integrand using $\frac{d}{dx}\big(e^{i \omega \psi(x)}\big) = i \omega \psi'(x) e^{i \omega \psi(x)}$: $\int_p^q e^{i \omega \psi(x)} \, dx = \frac{1}{i \omega} \int_p^q w(x) \, \frac{d}{dx}\!\left(e^{i \omega \psi(x)}\right) dx.$
10. Integrating by parts on $[p, q]$ (justified since $w$ and $e^{i\omega\psi}$ are $C^1$ on $[p, q]$) yields $\int_p^q e^{i \omega \psi(x)} \, dx = \frac{1}{i \omega} \Big(w(q) e^{i \omega \psi(q)} - w(p) e^{i \omega \psi(p)}\Big) - \frac{1}{i \omega} \int_p^q w'(x) e^{i \omega \psi(x)} \, dx.$
11. Taking absolute values, applying the triangle inequality, and using $|e^{i \omega \psi(x)}| = 1$ for real $\omega \psi(x)$ gives $\left|\int_p^q e^{i \omega \psi(x)} \, dx\right| \le \frac{1}{\omega} \left(|w(q)| + |w(p)| + \int_p^q |w'(x)| \, dx\right).$
12. Substituting step 8 into step 11 gives $\left|\int_p^q e^{i \omega \psi(x)} \, dx\right| \le \frac{1}{\omega} \Big(|w(q)| + |w(p)| + |w(q) - w(p)|\Big).$
13. Because $w(p)$ and $w(q)$ have the same sign (step 6), we have $|w(q) - w(p)| = \big|\,|w(q)| - |w(p)|\,\big|$.
14. For any two real numbers $r, s \ge 0$, the identity $r + s + |r - s| = 2 \max(r, s)$ holds (checking $r \ge s$ gives $r + s + r - s = 2r$, and $s \ge r$ gives $r + s + s - r = 2s$).
15. Applying step 14 with $r = |w(q)| \le 1$ and $s = |w(p)| \le 1$ gives $|w(q)| + |w(p)| + |w(q) - w(p)| = 2 \max(|w(p)|, |w(q)|) \le 2$.
16. Substituting step 15 into step 12 yields $\left|\int_p^q e^{i \omega \psi(x)} \, dx\right| \le 2 \omega^{-1} = z_1 \omega^{-1}$, completing the base case $m = 1$.
17. Now fix an integer $m \ge 2$ and assume inductively that the inequality holds for order $m - 1$ with constant $z_{m-1} = 2^m - 2$.
18. Let $\psi \in C^m([p, q]; \mathbb{R})$ satisfy $|\psi^{(m)}(x)| \ge 1$ for all $x \in [p, q]$, and fix $\omega > 0$.
19. Because $\psi^{(m)}$ is continuous on $[p, q]$ and $|\psi^{(m)}(x)| \ge 1$, the intermediate value theorem forces $\psi^{(m)}$ to have constant sign: either $\psi^{(m)}(x) \ge 1$ for all $x \in [p, q]$ or $\psi^{(m)}(x) \le -1$ for all $x \in [p, q]$.
20. By the mean value theorem, $\psi^{(m-1)}$ is strictly monotone on $[p, q]$ (strictly increasing if $\psi^{(m)} \ge 1$, strictly decreasing if $\psi^{(m)} \le -1$), and for any two points $x, y \in [p, q]$, $|\psi^{(m-1)}(x) - \psi^{(m-1)}(y)| = |\psi^{(m)}(\zeta)| \cdot |x - y| \ge |x - y|$ for some $\zeta$ strictly between $x$ and $y$.
21. Because $|\psi^{(m-1)}|$ is continuous on the compact interval $[p, q]$, it attains its global minimum at some point $z \in [p, q]$: $|\psi^{(m-1)}(z)| = \min_{x \in [p, q]} |\psi^{(m-1)}(x)|$.
22. Set the excision radius $\eta := \omega^{-1/m} > 0$, and distinguish two exhaustive cases according to whether $\psi^{(m-1)}(z) = 0$.
23. Case 1: $\psi^{(m-1)}(z) = 0$.
24. Define the middle interval $M_0 := [p, q] \cap [z - \eta, z + \eta]$, the left remainder $M_L := [p, z - \eta]$ (considered empty when $z - \eta \le p$), and the right remainder $M_R := [z + \eta, q]$ (considered empty when $z + \eta \ge q$).
25. Then $[p, q] = M_L \cup M_0 \cup M_R$ with intersections of measure zero, so by the triangle inequality $\left|\int_p^q e^{i \omega \psi(x)} \, dx\right| \le \left|\int_{M_0} e^{i \omega \psi(x)} \, dx\right| + \left|\int_{M_L} e^{i \omega \psi(x)} \, dx\right| + \left|\int_{M_R} e^{i \omega \psi(x)} \, dx\right|,$ where an integral over an empty set is $0$.
26. For $M_0$, because $M_0 \subseteq [z - \eta, z + \eta]$ has length at most $2\eta$ and $|e^{i \omega \psi(x)}| = 1$, we have $\left|\int_{M_0} e^{i \omega \psi(x)} \, dx\right| \le 2\eta$.
27. Next examine $M_L$ when $p < z - \eta$ (so $M_L = [p, z - \eta]$ is a non-degenerate compact interval).
28. For every $x \in M_L$, we have $|x - z| = z - x \ge \eta$, so step 20 together with $\psi^{(m-1)}(z) = 0$ yields $|\psi^{(m-1)}(x)| = |\psi^{(m-1)}(x) - \psi^{(m-1)}(z)| \ge |x - z| \ge \eta$.
29. Rescale the phase and frequency by setting $\tilde{\psi}(x) := \eta^{-1} \psi(x)$ and $\tilde{\omega} := \omega \eta > 0$, so that $\tilde{\omega} \tilde{\psi}(x) = \omega \psi(x)$ identically on $M_L$.
30. Verify all hypotheses of the induction hypothesis for order $m - 1$ on $M_L$: first, $\tilde{\psi} \in C^m(M_L; \mathbb{R}) \subseteq C^{\max(m-1, 2)}(M_L; \mathbb{R})$ since $m \ge 2$ implies $m = \max(m, 2) \ge \max(m - 1, 2)$.
31. Second, $|\tilde{\psi}^{(m-1)}(x)| = \eta^{-1} |\psi^{(m-1)}(x)| \ge 1$ for all $x \in M_L$ by step 28.
32. Third, in the special case $m = 2$ (where $m - 1 = 1$), $\tilde{\psi}' = \eta^{-1} \psi'$ is strictly monotone on $M_L$ by step 20.
33. Applying the induction hypothesis of order $m - 1$ to $(\tilde{\psi}, \tilde{\omega})$ on $M_L$ therefore gives $\left|\int_{M_L} e^{i \omega \psi(x)} \, dx\right| = \left|\int_{M_L} e^{i \tilde{\omega} \tilde{\psi}(x)} \, dx\right| \le z_{m-1} (\omega \eta)^{-1/(m-1)}.$
34. When $M_L$ is empty, the left-hand integral is $0 \le z_{m-1} (\omega \eta)^{-1/(m-1)}$ trivially.
35. By the exact same argument on $M_R = [z + \eta, q]$ (when $z + \eta < q$, every $x \in M_R$ satisfies $x - z \ge \eta$, so $|\tilde{\psi}^{(m-1)}(x)| \ge 1$ and $\tilde{\psi}'$ is monotone when $m = 2$), we also have $\left|\int_{M_R} e^{i \omega \psi(x)} \, dx\right| \le z_{m-1} (\omega \eta)^{-1/(m-1)}.$
36. Combining steps 25, 26, 33, and 35 gives $\left|\int_p^q e^{i \omega \psi(x)} \, dx\right| \le 2\eta + 2 z_{m-1} (\omega \eta)^{-1/(m-1)}$.
37. Substituting $\eta = \omega^{-1/m}$ gives $\omega \eta = \omega^{(m-1)/m}$ and hence $(\omega \eta)^{-1/(m-1)} = \omega^{-1/m}$, yielding $\left|\int_p^q e^{i \omega \psi(x)} \, dx\right| \le (2 + 2 z_{m-1}) \omega^{-1/m} = \big(2 + 2(2^m - 2)\big) \omega^{-1/m} = (2^{m+1} - 2) \omega^{-1/m} = z_m \omega^{-1/m}.$
38. Now treat Case 2: $\psi^{(m-1)}(z) \neq 0$.
39. Because $\psi^{(m-1)}$ is continuous on $[p, q]$ and never vanishes (since $|\psi^{(m-1)}(x)| \ge |\psi^{(m-1)}(z)| > 0$ for all $x \in [p, q]$), $\psi^{(m-1)}$ has constant sign throughout $[p, q]$.
40. Moreover, because $\psi^{(m-1)}$ is strictly monotone (step 20) and of constant sign, its minimum magnitude must occur at one of the two endpoints: $z = p$ (when $\psi^{(m-1)} > 0$ is increasing or $\psi^{(m-1)} < 0$ is decreasing) or $z = q$ (in the opposite two cases).
41. Observe further that for every $x \in [p, q]$, $\psi^{(m-1)}(x)$ and $\psi^{(m-1)}(z)$ have the same sign with $|\psi^{(m-1)}(x)| \ge |\psi^{(m-1)}(z)| > 0$, so $|\psi^{(m-1)}(x)| = |\psi^{(m-1)}(z)| + |\psi^{(m-1)}(x) - \psi^{(m-1)}(z)| > |\psi^{(m-1)}(x) - \psi^{(m-1)}(z)| \ge |x - z|$ by step 20.
42. Suppose $z = p$. If $q - p \le \eta$, then $\left|\int_p^q e^{i \omega \psi(x)} \, dx\right| \le q - p \le \eta < z_m \omega^{-1/m}$ (since $z_m = 2^{m+1} - 2 \ge 6$ for $m \ge 2$).
43. If $q - p > \eta$, split $[p, q] = [p, p + \eta] \cup [p + \eta, q]$; the first piece has integral magnitude at most $\eta$.
44. On $[p + \eta, q]$, every $x$ satisfies $x - p \ge \eta$, so step 41 gives $|\psi^{(m-1)}(x)| > \eta$; setting $\tilde{\psi} := \eta^{-1}\psi$ and $\tilde{\omega} := \omega \eta$ satisfies all hypotheses of order $m - 1$ (including monotonicity of $\tilde{\psi}'$ when $m = 2$), giving $\left|\int_{p+\eta}^q e^{i\omega\psi(x)} dx\right| \le z_{m-1}(\omega \eta)^{-1/(m-1)}$.
45. Summing both pieces at $\eta = \omega^{-1/m}$ gives $\left|\int_p^q e^{i\omega\psi(x)} dx\right| \le (1 + z_{m-1}) \omega^{-1/m} < (2 + 2 z_{m-1}) \omega^{-1/m} = z_m \omega^{-1/m}$.
46. The symmetric subcase $z = q$ splits $[p, q] = [p, q - \eta] \cup [q - \eta, q]$ when $q - p > \eta$ (and is bounded by $\eta$ when $q - p \le \eta$), yielding the identical bound $(1 + z_{m-1}) \omega^{-1/m} < z_m \omega^{-1/m}$.
47. Thus the claimed inequality with $z_m = 2^{m+1} - 2$ holds in both Case 1 and Case 2, completing the induction on $m \ge 1$.
