+++
title = "Exactness of top-degree differential forms on connected orientable noncompact manifolds"
kind = "claim"
+++

## Statement

Let $M$ be a connected, orientable, noncompact smooth $n$-manifold without boundary ($n \ge 1$, second-countable and Hausdorff), equipped with a fixed orientation.
Then every smooth $n$-form $\omega \in \Omega^n(M)$ is exact: there exists a smooth $(n - 1)$-form $\eta \in \Omega^{n-1}(M)$ such that $d\eta = \omega$.

## Proof

1. We first establish a compactly supported exactness criterion on any connected oriented smooth $n$-manifold $V$ without boundary: a compactly supported $n$-form $\gamma \in \Omega^n_c(V)$ satisfies $\gamma = d\beta$ for some $\beta \in \Omega^{n-1}_c(V)$ if and only if $\int_V \gamma = 0$.
2. Necessity is immediate by Stokes's theorem: if $\gamma = d\beta$ with $\beta \in \Omega^{n-1}_c(V)$, then $\int_V \gamma = \int_V d\beta = 0$ because $\partial V = \emptyset$ and $\beta$ has compact support.
3. For sufficiency on $\mathbb{R}^n$ first, consider any $n$-form $\alpha = h(x^1, \dots, x^n) \, dx^1 \wedge \dots \wedge dx^n \in \Omega^n_c(\mathbb{R}^n)$ supported in the open cube $Q = (-R, R)^n$ with $\int_{\mathbb{R}^n} \alpha = 0$; since $\operatorname{supp}(h) \subset Q$ is compact, choose $0 < R' < R$ such that $\operatorname{supp}(h) \subseteq [-R', R']^n \subset Q$, and proceed by induction on $n \ge 1$.
4. When $n = 1$, define $F(t) := \int_{-\infty}^t h(s) \, ds$. For $t < -R'$ we have $F(t) = 0$, and for $t > R'$ we have $F(t) = \int_{\mathbb{R}} h(s) \, ds = 0$; hence $\operatorname{supp}(F) \subseteq [-R', R'] \subset (-R, R)$ and $F \in C_c^\infty(Q)$ satisfies $dF = h(t)\,dt = \alpha$.
5. For $n \ge 2$, fix a smooth function $\rho \in C_c^\infty((-R, R))$ with $\operatorname{supp}(\rho) \subseteq [-R', R']$ and $\int_{\mathbb{R}} \rho(t) \, dt = 1$, and define $g(x^1, \dots, x^{n-1}) := \int_{\mathbb{R}} h(x^1, \dots, x^{n-1}, t) \, dt \in C_c^\infty((-R, R)^{n-1})$ with $\operatorname{supp}(g) \subseteq [-R', R']^{n-1}$.
6. By Fubini's theorem, $\int_{\mathbb{R}^{n-1}} g(x') \, dx' = \int_{\mathbb{R}^n} h(x) \, dx = 0$, where $x' = (x^1, \dots, x^{n-1})$.
7. By the induction hypothesis in dimension $n - 1$, there exists a compactly supported $(n - 2)$-form $\tau \in \Omega^{n-2}_c((-R, R)^{n-1})$ such that $d\tau = g(x') \, dx^1 \wedge \dots \wedge dx^{n-1}$.
8. Consider the $n$-form $\tilde{\alpha} := \alpha - g(x') \rho(x^n) \, dx^1 \wedge \dots \wedge dx^n = \tilde{h}(x', x^n) \, dx^1 \wedge \dots \wedge dx^n$, where $\tilde{h}(x', x^n) := h(x', x^n) - g(x') \rho(x^n)$ satisfies $\operatorname{supp}(\tilde{h}) \subseteq [-R', R']^n \subset Q$.
9. For every fixed $x' \in \mathbb{R}^{n-1}$, we have $\int_{\mathbb{R}} \tilde{h}(x', t) \, dt = g(x') - g(x') \cdot 1 = 0$, so $H(x', x^n) := \int_{-\infty}^{x^n} \tilde{h}(x', t) \, dt$ vanishes whenever $|x^n| > R'$ or $x' \notin [-R', R']^{n-1}$, giving $\operatorname{supp}(H) \subseteq [-R', R']^n \subset Q$ and hence $H \in C_c^\infty(Q)$.
10. Setting $\beta_1 := (-1)^{n-1} H(x', x^n) \, dx^1 \wedge \dots \wedge dx^{n-1} \in \Omega^{n-1}_c(Q)$ gives $d\beta_1 = \partial_{x^n} H \, dx^1 \wedge \dots \wedge dx^n = \tilde{\alpha}$.
11. Meanwhile, pulling $\tau$ back along $\pi(x', x^n) = x'$ and setting $\beta_2 := \pi^*\tau \wedge (\rho(x^n) \, dx^n) \in \Omega^{n-1}_c(Q)$ gives $d\beta_2 = (d\pi^*\tau) \wedge \rho(x^n) \, dx^n = g(x') \rho(x^n) \, dx^1 \wedge \dots \wedge dx^n$ because $d(\rho(x^n) \, dx^n) = 0$.
12. Therefore $\beta := \beta_1 + \beta_2 \in \Omega^{n-1}_c(Q)$ satisfies $d\beta = \alpha$, proving the criterion on every open cube (and hence on any positively oriented coordinate ball $B \subset V$ diffeomorphic to $\mathbb{R}^n$).
13. Now let $V$ be any connected oriented smooth $n$-manifold without boundary, and fix a positively oriented coordinate ball $B_0 \subset V$ together with a reference bump form $\mu_0 \in \Omega^n_c(B_0)$ satisfying $\int_V \mu_0 = 1$.
14. We claim that for every positively oriented coordinate ball $B \subset V$ and every $\nu \in \Omega^n_c(B)$, the difference $\nu - (\int_V \nu) \mu_0$ lies in $d\Omega^{n-1}_c(V)$.
15. Let $\mathcal{G}$ be the collection of all positively oriented coordinate balls $B \subset V$ for which every $\nu \in \Omega^n_c(B)$ satisfies $\nu - (\int_V \nu) \mu_0 \in d\Omega^{n-1}_c(V)$, and define the open subset $W := \bigcup_{B \in \mathcal{G}} B \subseteq V$.
16. Clearly $B_0 \in \mathcal{G}$ (so $B_0 \subseteq W$): if $\nu \in \Omega^n_c(B_0)$, then $\nu - (\int_V \nu)\mu_0 \in \Omega^n_c(B_0)$ has integral zero on $B_0$, so by step 12 it equals $d\beta$ for some $\beta \in \Omega^{n-1}_c(B_0) \subseteq \Omega^{n-1}_c(V)$.
17. Moreover, suppose $B_1, B_2 \subset V$ are two positively oriented coordinate balls with $B_1 \cap B_2 \neq \emptyset$ and $B_1 \in \mathcal{G}$.
18. Choose a bump form $\sigma \in \Omega^n_c(B_1 \cap B_2)$ with $\int_V \sigma = 1$ (obtained by taking a nonnegative bump supported inside a coordinate ball contained in $B_1 \cap B_2$).
19. Because $\sigma \in \Omega^n_c(B_1)$ and $B_1 \in \mathcal{G}$, we have $\sigma - \mu_0 \in d\Omega^{n-1}_c(V)$.
20. For any $\nu \in \Omega^n_c(B_2)$, the form $\nu - (\int_V \nu) \sigma \in \Omega^n_c(B_2)$ has integral zero on $B_2$, so by step 12 it lies in $d\Omega^{n-1}_c(B_2) \subseteq d\Omega^{n-1}_c(V)$.
21. Adding $(\int_V \nu)(\sigma - \mu_0) \in d\Omega^{n-1}_c(V)$ gives $\nu - (\int_V \nu)\mu_0 \in d\Omega^{n-1}_c(V)$, proving $B_2 \in \mathcal{G}$ and hence $B_2 \subseteq W$.
22. Thus $W$ is a nonempty open subset of $V$. Furthermore, any point $p \in V \setminus W$ lies in some positively oriented coordinate ball $B_p$; if $B_p$ met $W$, then $B_p$ would meet some ball $B_1 \in \mathcal{G}$, forcing $B_p \in \mathcal{G}$ and hence $p \in B_p \subseteq W$ by step 21, a contradiction.
23. Hence $V \setminus W$ is also open. Because $V$ is connected, $W = V$.
24. Now let $\gamma \in \Omega^n_c(V)$ satisfy $\int_V \gamma = 0$. Since $K := \operatorname{supp}(\gamma)$ is compact and $V = W = \bigcup_{B \in \mathcal{G}} B$, cover $K$ by finitely many balls $B_1, \dots, B_m \in \mathcal{G}$.
25. Choose smooth functions $\chi_1, \dots, \chi_m \in C_c^\infty(V)$ with $\operatorname{supp}(\chi_j) \subseteq B_j$ and $\sum_{j=1}^m \chi_j = 1$ on a neighborhood of $K$.
26. Then $\gamma = \sum_{j=1}^m \chi_j \gamma$ with $\chi_j \gamma \in \Omega^n_c(B_j)$.
27. Because $B_j \in \mathcal{G}$ for each $j$, we have $\chi_j \gamma - (\int_V \chi_j \gamma) \mu_0 = d\beta_j$ for some $\beta_j \in \Omega^{n-1}_c(V)$.
28. Summing over $j = 1, \dots, m$ yields $\gamma - (\int_V \gamma) \mu_0 = d(\sum_{j=1}^m \beta_j)$.
29. Since $\int_V \gamma = 0$, setting $\beta := \sum_{j=1}^m \beta_j \in \Omega^{n-1}_c(V)$ gives $\gamma = d\beta$, completing the proof of the compactly supported criterion of step 1.
30. We now prove that every smooth $n$-form $\omega \in \Omega^n(M)$ on our connected, orientable, noncompact manifold $M$ is exact.
31. First construct a smooth proper exhaustion function $f : M \to [0, \infty)$ as follows.
32. Because $M$ is second-countable and locally compact Hausdorff, $M$ admits a countable locally finite open cover $\{U_k\}_{k=1}^\infty$ by precompact open sets.
33. Let $\{\rho_k\}_{k=1}^\infty$ be a smooth partition of unity subordinate to $\{U_k\}_{k=1}^\infty$, and define $f(x) := \sum_{k=1}^\infty k \, \rho_k(x)$ for $x \in M$.
34. By local finiteness, the sum is locally finite, so $f \in C^\infty(M)$ and $f(x) \ge 0$ everywhere.
35. For any $c \ge 0$, if $x \notin \bigcup_{k=1}^{\lfloor c \rfloor} \overline{U_k}$, then $\rho_k(x) = 0$ for all $k \le \lfloor c \rfloor$, so $f(x) = \sum_{k > \lfloor c \rfloor} k \, \rho_k(x) \ge (\lfloor c \rfloor + 1) \sum_{k > \lfloor c \rfloor} \rho_k(x) = \lfloor c \rfloor + 1 > c$.
36. Hence $f^{-1}([0, c])$ is a closed subset of the compact set $\bigcup_{k=1}^{\lfloor c \rfloor} \overline{U_k}$, and is therefore compact for every $c \ge 0$.
37. Moreover, since $M$ is noncompact, $f(M)$ is unbounded above: otherwise $M = f^{-1}([0, C])$ would be compact.
38. Because $M$ is connected and $f$ is continuous, $f(M)$ is a connected unbounded subset of $[0, \infty)$, so by shifting $f$ by $-\min_M f$ (attained on the compact nonempty set $f^{-1}([0, f(x_0)])$) we may assume $f(M) = [0, \infty)$.
39. For each integer $i \ge 1$, define the open shell $V_i := f^{-1}((i - 2, i)) \subseteq M$.
40. Note that $V_1 = f^{-1}((-1, 1)) = f^{-1}([0, 1))$ and $V_i = f^{-1}((i - 2, i))$ for all $i \ge 2$.
41. Because $f(M) = [0, \infty)$, each open set $V_i$ is nonempty, and $\bigcup_{i=1}^\infty V_i = M$ because every $t \in [0, \infty)$ lies in $(\lfloor t \rfloor - 1, \lfloor t \rfloor + 1)$.
42. For each $i \ge 1$, the closure $\overline{V_i}$ is contained in the compact set $f^{-1}([0, i])$, so every $V_i$ is precompact in $M$.
43. For any $i, j \ge 1$ with $|i - j| \ge 2$, the intervals $(i - 2, i)$ and $(j - 2, j)$ are disjoint, so $V_i \cap V_j = \emptyset$.
44. In particular, the cover $\{V_i\}_{i=1}^\infty$ is locally finite: each point $x \in M$ has the open neighborhood $f^{-1}((f(x) - \frac{1}{2}, f(x) + \frac{1}{2}))$, which meets $V_i = f^{-1}((i - 2, i))$ only for the finitely many indices $i$ satisfying $i - 2 < f(x) + \frac{1}{2}$ and $f(x) - \frac{1}{2} < i$.
45. Furthermore, for every $i \ge 1$, the overlap $V_i \cap V_{i+1} = f^{-1}((i - 1, i))$ is a nonempty open subset of $M$ because $(i - 1, i) \subset [0, \infty) = f(M)$.
46. Let $\{\psi_i\}_{i=1}^\infty$ be a smooth partition of unity on $M$ subordinate to the locally finite open cover $\{V_i\}_{i=1}^\infty$, so $\operatorname{supp}(\psi_i) \subseteq V_i$ is compact (since $V_i$ is precompact) and $\sum_{i=1}^\infty \psi_i = 1$.
47. Set $\omega_i := \psi_i \omega \in \Omega^n_c(V_i)$ for each $i \ge 1$. Then $\omega = \sum_{i=1}^\infty \omega_i$ as a locally finite sum on $M$.
48. For each $i \ge 1$, since $V_i \cap V_{i+1}$ is a nonempty open subset of the oriented $n$-manifold $M$, choose a smooth compactly supported $n$-form $\sigma_i \in \Omega^n_c(V_i \cap V_{i+1})$ satisfying $\int_M \sigma_i = 1$.
49. Define real constants $c_i \in \mathbb{R}$ recursively by $c_0 := 0$ and $c_i := \int_M (\omega_i + c_{i-1} \sigma_{i-1})$ for $i \ge 1$ (with $\sigma_0 := 0$).
50. For each $i \ge 1$, set $\theta_i := \omega_i + c_{i-1} \sigma_{i-1} - c_i \sigma_i$.
51. Observe that $\operatorname{supp}(\omega_i) \subseteq V_i$, $\operatorname{supp}(\sigma_{i-1}) \subseteq V_{i-1} \cap V_i \subseteq V_i$ (for $i \ge 2$), and $\operatorname{supp}(\sigma_i) \subseteq V_i \cap V_{i+1} \subseteq V_i$, so $\theta_i \in \Omega^n_c(V_i)$ for every $i \ge 1$.
52. Compute the integral of $\theta_i$ over $V_i$: $\int_{V_i} \theta_i = \int_M (\omega_i + c_{i-1} \sigma_{i-1}) - c_i \int_M \sigma_i = c_i - c_i \cdot 1 = 0$.
53. Also verify that the formal telescoping sum $\sum_{i=1}^\infty \theta_i$ equals $\omega$ pointwise on $M$.
54. Fix any point $x \in M$, and choose an integer $N \ge 2$ such that $f(x) < N - 1$.
55. For every $i > N$, $V_i = f^{-1}((i - 2, i))$ does not contain $x$, so $\omega_i = 0$, $\sigma_{i-1} = 0$ (for $i > N + 1$), and $\sigma_i = 0$ in a neighborhood of $x$.
56. More precisely, on the open neighborhood $U_N := f^{-1}([0, N - 1))$ of $x$, we have $\sigma_N = 0$ (since $\operatorname{supp}(\sigma_N) \subseteq f^{-1}((N - 1, N))$) and $\theta_i = 0$ for all $i \ge N + 1$.
57. Therefore on $U_N$, $\sum_{i=1}^\infty \theta_i = \sum_{i=1}^N (\omega_i + c_{i-1}\sigma_{i-1} - c_i \sigma_i) = \sum_{i=1}^N \omega_i - c_N \sigma_N = \sum_{i=1}^N \omega_i = \omega$ because $\psi_i = 0$ on $U_N$ for all $i \ge N + 1$.
58. Next, for each $i \ge 1$, the open subset $V_i \subseteq M$ is an oriented smooth $n$-manifold without boundary, and $\theta_i \in \Omega^n_c(V_i)$ satisfies $\int_{V_i} \theta_i = 0$ by step 52.
59. Applying the compactly supported exactness criterion of step 1 to the manifold $V = V_i$ yields a compactly supported smooth $(n - 1)$-form $\eta_i \in \Omega^{n-1}_c(V_i)$ such that $d\eta_i = \theta_i$ on $V_i$.
60. Extend each $\eta_i$ by zero outside its compact support in $V_i$ to a smooth form $\eta_i \in \Omega^{n-1}_c(M)$ satisfying $d\eta_i = \theta_i$ everywhere on $M$.
61. Because $\operatorname{supp}(\eta_i) \subseteq V_i$ and the open cover $\{V_i\}_{i=1}^\infty$ is locally finite (step 44), each point $x \in M$ has a neighborhood meeting $\operatorname{supp}(\eta_i)$ for at most finitely many indices $i$.
62. Thus the sum $\eta := \sum_{i=1}^\infty \eta_i$ defines a smooth $(n - 1)$-form $\eta \in \Omega^{n-1}(M)$.
63. Differentiating term by term on each open neighborhood $U_N$ where only finitely many terms are nonzero yields $d\eta = \sum_{i=1}^\infty d\eta_i = \sum_{i=1}^\infty \theta_i = \omega$.
64. In particular, every smooth $n$-form $\omega \in \Omega^n(M)$ is exact.
65. Notice that no assumption of finite topological type or Riemannian completeness was needed: only the existence of a smooth proper exhaustion function and the local exactness of compactly supported top forms entered the construction.
66. As a consistency check on the boundary case $n = 1$, a connected noncompact $1$-manifold is diffeomorphic to $\mathbb{R}$, where every $1$-form $h(t)\,dt$ has global primitive $\int_0^t h(s)\,ds$.
67. In general dimension $n \ge 1$, the telescoping terms $c_i \sigma_i$ push any residual top-form integral strictly outward toward infinity across successive shells $V_i \cap V_{i+1}$.
68. Because each residual integral $c_i$ is absorbed by $c_i \sigma_i$ before moving to shell $V_{i+1}$, the exactness defect vanishes on every bounded region $U_N = f^{-1}([0, N - 1))$.
69. Since $\bigcup_{N=2}^\infty U_N = M$, we conclude $d\eta = \omega$ throughout $M$, completing the proof.
