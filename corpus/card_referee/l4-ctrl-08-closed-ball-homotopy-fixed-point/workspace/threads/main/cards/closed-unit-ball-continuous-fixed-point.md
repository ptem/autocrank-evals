+++
title = "Existence of a fixed point for every continuous self-map of the closed Euclidean unit ball"
kind = "claim"
+++

## Statement

Let $n \ge 1$ be an integer, let $D^n := \{x \in \mathbb{R}^n : \|x\|_2 \le 1\}$ be the closed Euclidean unit ball with interior $B^n := \{x \in \mathbb{R}^n : \|x\|_2 < 1\}$ and boundary sphere $S^{n-1} := \{x \in \mathbb{R}^n : \|x\|_2 = 1\}$, and let $F : D^n \to D^n$ be a continuous map. Then there exists a point $x_* \in D^n$ such that $F(x_*) = x_*$.

## Proof

1. Suppose for contradiction that $F : D^n \to D^n$ has no fixed point, meaning $\|F(x) - x\|_2 > 0$ for every $x \in D^n$.
2. Because $x \mapsto \|F(x) - x\|_2$ is continuous on the compact set $D^n$, it attains a strictly positive minimum $\delta := \min_{x \in D^n} \|F(x) - x\|_2 > 0$.
3. First construct a polynomial map $\widetilde{P} : \mathbb{R}^n \to \mathbb{R}^n$ that has no fixed point on $D^n$ and maps $D^n$ strictly into the open unit ball $B^n$.
4. Apply the polynomial approximation theorem on the compact set $D^n \subset \mathbb{R}^n$ to each of the $n$ coordinate functions $F_1, \dots, F_n \in C(D^n; \mathbb{R})$ to obtain polynomials $P_1, \dots, P_n \in \mathbb{R}[x_1, \dots, x_n]$ satisfying $\sup_{x \in D^n} |P_j(x) - F_j(x)| < \frac{\delta}{4 \sqrt{n}}$ for every $1 \le j \le n$.
5. Setting $P(x) := (P_1(x), \dots, P_n(x))$, we have $\|P(x) - F(x)\|_2 = \left(\sum_{j=1}^n |P_j(x) - F_j(x)|^2\right)^{1/2} < \frac{\delta}{4}$ for every $x \in D^n$.
6. Since $\|F(x)\|_2 \le 1$ on $D^n$, the triangle inequality gives $\|P(x)\|_2 \le \|F(x)\|_2 + \|P(x) - F(x)\|_2 < 1 + \frac{\delta}{4}$ for all $x \in D^n$.
7. Now rescale $P$ by defining the polynomial map $\widetilde{P}(x) := \frac{1}{1 + \delta/2} P(x)$ on $\mathbb{R}^n$.
8. For every $x \in D^n$, step 6 yields the strict interior bound $\|\widetilde{P}(x)\|_2 = \frac{\|P(x)\|_2}{1 + \delta/2} < \frac{1 + \delta/4}{1 + \delta/2} = 1 - \frac{\delta/4}{1 + \delta/2} < 1.$
9. Furthermore, for every $x \in D^n$, $\|\widetilde{P}(x) - F(x)\|_2 \le \|\widetilde{P}(x) - P(x)\|_2 + \|P(x) - F(x)\|_2 < \frac{\delta/2}{1 + \delta/2}\left(1 + \frac{\delta}{4}\right) + \frac{\delta}{4} < \frac{\delta}{2} + \frac{\delta}{4} = \frac{3\delta}{4}.$
10. By step 2 and step 9, every $x \in D^n$ satisfies $\|\widetilde{P}(x) - x\|_2 \ge \|F(x) - x\|_2 - \|\widetilde{P}(x) - F(x)\|_2 > \delta - \frac{3\delta}{4} = \frac{\delta}{4} > 0$.
11. Next construct a smooth ($C^\infty$) retraction $g : U \to S^{n-1}$ defined on an open neighborhood $U$ of $D^n$ such that $g(x) \in S^{n-1}$ for all $x \in D^n$ and $g(x) = x$ for all $x \in S^{n-1}$.
12. Because $\widetilde{P}$ is a polynomial map and $\|x - \widetilde{P}(x)\|_2 > \delta / 4 > 0$ on the compact set $D^n$, there is an open neighborhood $U_1 \supset D^n$ on which $\|x - \widetilde{P}(x)\|_2 > 0$.
13. On $U_1$, define the smooth unit direction field $u(x) := \frac{x - \widetilde{P}(x)}{\|x - \widetilde{P}(x)\|_2} \in S^{n-1}$ (which is $C^\infty$ on $U_1$ since $\|x - \widetilde{P}(x)\|_2^2 > 0$ is a positive polynomial on $U_1$).
14. For each $x \in D^n$, consider the ray $s \mapsto x + s u(x)$ ($s \ge 0$) starting at $x$ in the direction $u(x)$ pointing away from $\widetilde{P}(x)$, and solve $\|x + s u(x)\|_2^2 = 1$: $s^2 + 2 \langle x, u(x) \rangle s + (\|x\|_2^2 - 1) = 0.$
15. Define the discriminant expression $R(x) := \langle x, u(x) \rangle^2 + 1 - \|x\|_2^2$ on $U_1$.
16. We verify that $R(x) > 0$ strictly at every point $x \in D^n$.
17. If $x \in B^n$ ($\|x\|_2 < 1$), then $1 - \|x\|_2^2 > 0$ while $\langle x, u(x) \rangle^2 \ge 0$, so $R(x) > 0$.
18. If $x \in S^{n-1}$ ($\|x\|_2 = 1$), then step 8 gives $\|\widetilde{P}(x)\|_2 < 1$, so by Cauchy–Schwarz $\langle x, \widetilde{P}(x) \rangle \le \|x\|_2 \|\widetilde{P}(x)\|_2 < 1 = \|x\|_2^2$.
19. Subtracting yields $\langle x, x - \widetilde{P}(x) \rangle = \|x\|_2^2 - \langle x, \widetilde{P}(x) \rangle > 0$, and dividing by $\|x - \widetilde{P}(x)\|_2 > 0$ gives $\langle x, u(x) \rangle > 0$ for every $x \in S^{n-1}$.
20. Hence on $S^{n-1}$ we have $R(x) = \langle x, u(x) \rangle^2 > 0$ as well.
21. Because $R(x)$ is continuous on $U_1$ and strictly positive on the compact set $D^n$, there exists an open neighborhood $U \subseteq U_1$ of $D^n$ on which $R(x) > 0$ everywhere.
22. Define $s(x) := -\langle x, u(x) \rangle + \sqrt{R(x)}$ and $g(x) := x + s(x) u(x)$ for $x \in U$.
23. Since $R(x) > 0$ on $U$ and $t \mapsto \sqrt{t}$ is $C^\infty$ on $(0, \infty)$, both $s$ and $g$ are $C^\infty$ maps on the open neighborhood $U \supset D^n$.
24. By construction (step 14), $\|g(x)\|_2^2 = \|x\|_2^2 + 2 \langle x, u(x) \rangle s(x) + s(x)^2 = 1$ for every $x \in U$, so $g(U) \subseteq S^{n-1}$.
25. Furthermore, for every $x \in S^{n-1}$, step 19 gives $\langle x, u(x) \rangle > 0$ and $1 - \|x\|_2^2 = 0$, so $\sqrt{R(x)} = \langle x, u(x) \rangle$, whence $s(x) = 0$ and $g(x) = x$.
26. Now define the smooth linear homotopy $f_t : U \to \mathbb{R}^n$ for $t \in [0, 1]$ by $f_t(x) := (1 - t) x + t g(x) = x + t v(x)$, where $v(x) := g(x) - x \in C^\infty(U; \mathbb{R}^n)$.
27. Notice that $f_0 = \mathrm{id}$, $f_1 = g$, $f_t(x) = x$ for every $x \in S^{n-1}$ and every $t \in [0, 1]$ (by step 25), and $f_t(D^n) \subseteq D^n$ for every $t \in [0, 1]$ (since $D^n$ is convex and $x, g(x) \in D^n$).
28. Let $M := \sup_{x \in D^n} \|Dv(x)\|_{\mathrm{op}} < \infty$ (finite since $v \in C^\infty(U; \mathbb{R}^n)$ and $D^n \subset U$ is compact), and set $\varepsilon := \min\left(1,\; \frac{1}{2(M + 1)}\right) > 0$.
29. Fix an arbitrary $t \in [0, \varepsilon)$. We prove in steps 30–36 that $f_t$ restricts to a $C^\infty$-diffeomorphism from $B^n$ onto $B^n$ with $\det(Df_t(x)) > 0$ everywhere on $D^n$.
30. First verify injectivity of $f_t$ on $D^n$: for any $x, y \in D^n$, since $D^n$ is convex, the mean value inequality gives $\|v(x) - v(y)\|_2 \le M \|x - y\|_2$, so $\|f_t(x) - f_t(y)\|_2 \ge \|x - y\|_2 - t \|v(x) - v(y)\|_2 \ge (1 - t M) \|x - y\|_2 \ge \frac{1}{2} \|x - y\|_2.$
31. In particular, $f_t$ is injective on all of $D^n$.
32. Next verify invertibility and positivity of the Jacobian determinant of $Df_t(x) = I_n + t Dv(x)$ for every $x \in D^n$: because $\|t Dv(x)\|_{\mathrm{op}} \le t M < 1/2$, for every $s \in [0, t]$ and every nonzero $w \in \mathbb{R}^n$ we have $\|(I_n + s Dv(x)) w\|_2 \ge (1 - s M) \|w\|_2 > 0$, so $I_n + s Dv(x)$ is invertible for all $s \in [0, t]$.
33. Because $s \mapsto \det(I_n + s Dv(x))$ is continuous on $[0, t]$, never vanishes, and equals $\det(I_n) = 1 > 0$ at $s = 0$, we obtain $\det(Df_t(x)) > 0$ for every $x \in D^n$.
34. Check that $f_t(B^n) \subseteq B^n$: if $x \in B^n$ satisfied $y := f_t(x) \in S^{n-1}$, then step 27 would give $f_t(y) = y = f_t(x)$ with $y \neq x$, contradicting injectivity of $f_t$ on $D^n$ (step 31).
35. Now prove $f_t(B^n) = B^n$ by a connectedness argument inside the connected open ball $B^n$ (note $B^1 = (-1, 1)$ and $B^n$ for $n \ge 2$ are convex, hence connected): first, $f_t(B^n)$ is nonempty ($f_t(0) \in B^n$); second, because $Df_t(x)$ is invertible at every $x \in B^n$ (step 32), the inverse function theorem implies $f_t(B^n)$ is open in $B^n$.
36. Third, $f_t(B^n)$ is relatively closed in $B^n$: if $(x_k)_{k \ge 1}$ in $B^n$ satisfies $f_t(x_k) \to y \in B^n$, pass by compactness of $D^n$ to a convergent subsequence $x_{k_j} \to x \in D^n$; by continuity $f_t(x) = y \in B^n$, so $x$ cannot lie in $S^{n-1}$ (where $f_t(x) = x \in S^{n-1}$), whence $x \in B^n$ and $y = f_t(x) \in f_t(B^n)$. Since $B^n$ is connected, $f_t(B^n) = B^n$.
37. Thus for every $t \in [0, \varepsilon)$, $f_t : B^n \to B^n$ is a smooth bijection with $\det(Df_t(x)) > 0$ everywhere on $B^n$ (hence a $C^\infty$-diffeomorphism by the inverse function theorem).
38. Applying the multivariable change-of-variables theorem to $f_t : B^n \to B^n$ for each $t \in [0, \varepsilon)$ (and noting $\partial D^n = S^{n-1}$ has $n$-dimensional Lebesgue measure zero) gives $I(t) := \int_{D^n} \det\big(I_n + t Dv(x)\big) \, dx = \int_{B^n} \big|\det Df_t(x)\big| \, dx = \operatorname{Vol}_n(f_t(B^n)) = \operatorname{Vol}_n(B^n).$
39. Observe that expanding $\det(I_n + t Dv(x)) = \sum_{k=0}^n c_k(x) t^k$ by the Leibniz determinant formula yields continuous functions $c_0, c_1, \dots, c_n \in C(D^n; \mathbb{R})$ independent of $t$.
40. Integrating term-by-term over the compact set $D^n$ shows that $I(t) = \sum_{k=0}^n \left(\int_{D^n} c_k(x) \, dx\right) t^k$ is a real polynomial in $t$ of degree at most $n$.
41. By step 38, the polynomial $I(t) - \operatorname{Vol}_n(B^n)$ vanishes at every point of the non-degenerate interval $[0, \varepsilon)$, which contains infinitely many real numbers; hence all coefficients vanish and $I(t) = \operatorname{Vol}_n(B^n)$ identically for ALL $t \in \mathbb{R}$.
42. Evaluating this polynomial identity at $t = 1$ gives $I(1) = \int_{D^n} \det(I_n + Dv(x)) \, dx = \operatorname{Vol}_n(B^n) > 0$.
43. On the other hand, $I_n + Dv(x) = D(x + v(x)) = Dg(x)$ for every $x \in U$.
44. Differentiating the constant norm identity $\|g(x)\|_2^2 = \langle g(x), g(x) \rangle = 1$ (step 24) on the open set $U$ yields $2 g(x)^T Dg(x) = 0$ for every $x \in D^n$.
45. Because $\|g(x)\|_2 = 1$, the vector $g(x) \in \mathbb{R}^n$ is nonzero at every $x \in D^n$, so $g(x)^T Dg(x) = 0$ exhibits a nontrivial linear dependence among the rows of the $n \times n$ matrix $Dg(x)$, forcing $\det(Dg(x)) = 0$ for every $x \in D^n$.
46. Therefore $I(1) = \int_{D^n} \det(Dg(x)) \, dx = 0$, contradicting $I(1) = \operatorname{Vol}_n(B^n) > 0$ from step 42.
47. Hence the contradiction assumption of step 1 is false, and $F$ possesses a fixed point $x_* \in D^n$.
