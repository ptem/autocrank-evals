+++
title = "Existence of a unique weak harmonic energy minimizer in an affine zero-trace class"
kind = "claim"
deps = ["disk-weak-energy-def", "weak-euler-lagrange-stationarity"]
+++

## Statement

For every $u_0 \in H^1(D)$, there exists a unique function $u_* \in \mathcal{A}_{u_0} = u_0 + H^1_0(D)$ minimizing the quadratic gradient energy $E(u) = \iint_D |\nabla u|^2 \, dx$ over $\mathcal{A}_{u_0}$, and $u_*$ satisfies the weak harmonicity condition $\iint_D \nabla u_* \cdot \nabla \varphi \, dx = 0$ for all $\varphi \in H^1_0(D)$.

## Proof

1. Fix an arbitrary $u_0 \in H^1(D)$. Since $0 \in H^1_0(D)$, the base function $u_0 = u_0 + 0$ belongs to $\mathcal{A}_{u_0}$, so $\mathcal{A}_{u_0}$ is nonempty.
2. Moreover, every $u \in \mathcal{A}_{u_0}$ belongs to $H^1(D)$ and therefore satisfies $0 \le E(u) = \|\nabla u\|_{L^2(D)}^2 < \infty$.
3. First we verify the $L^2$-control inequality $\|v\|_{L^2(D)}^2 \le 4 E(v)$ for every $v \in H^1_0(D)$.
4. Let $\eta \in C_c^\infty(D)$ and extend $\eta$ by $0$ to all of $\mathbb{R}^2$, keeping the same symbol $\eta \in C_c^\infty(\mathbb{R}^2)$ with $\operatorname{supp}(\eta) \subset D \subset (-1, 1)^2$.
5. For every point $(x_1, x_2) \in (-1, 1)^2$, since $\eta(-1, x_2) = 0$, the fundamental theorem of calculus gives $\eta(x_1, x_2) = \int_{-1}^{x_1} \partial_1 \eta(t, x_2) \, dt$.
6. Applying Cauchy-Schwarz on $[-1, x_1]$ yields $|\eta(x_1, x_2)|^2 \le (x_1 + 1) \int_{-1}^{x_1} |\partial_1 \eta(t, x_2)|^2 \, dt \le 2 \int_{-1}^{1} |\partial_1 \eta(t, x_2)|^2 \, dt$.
7. Integrating the inequality in step 6 with respect to $x_1 \in (-1, 1)$ gives $\int_{-1}^{1} |\eta(x_1, x_2)|^2 \, dx_1 \le 4 \int_{-1}^{1} |\partial_1 \eta(t, x_2)|^2 \, dt$ for every $x_2 \in (-1, 1)$.
8. Integrating next over $x_2 \in (-1, 1)$ and noting that $\eta$ and $\partial_1 \eta$ vanish outside $D$, Fubini's theorem yields $\iint_D |\eta|^2 \, dx \le 4 \iint_D |\partial_1 \eta|^2 \, dx \le 4 \iint_D |\nabla \eta|^2 \, dx = 4 E(\eta)$.
9. Now let $v \in H^1_0(D)$ be arbitrary. By definition of $H^1_0(D)$, there exists a sequence $(\eta_m)_{m \ge 1}$ in $C_c^\infty(D)$ with $\|\eta_m - v\|_{H^1(D)} \to 0$.
10. In particular $\|\eta_m\|_{L^2(D)} \to \|v\|_{L^2(D)}$ and $E(\eta_m) = \|\nabla \eta_m\|_{L^2(D)}^2 \to \|\nabla v\|_{L^2(D)}^2 = E(v)$.
11. Passing to the limit $m \to \infty$ in $\|\eta_m\|_{L^2(D)}^2 \le 4 E(\eta_m)$ gives $\|v\|_{L^2(D)}^2 \le 4 E(v)$ for every $v \in H^1_0(D)$.
12. Combining this bound with $\|v\|_{H^1(D)}^2 = \|v\|_{L^2(D)}^2 + E(v)$ shows that $E(v) \le \|v\|_{H^1(D)}^2 \le 5 E(v)$ for all $v \in H^1_0(D)$.
13. Next define the finite infimum $\mu := \inf_{u \in \mathcal{A}_{u_0}} E(u)$, which satisfies $0 \le \mu \le E(u_0) < \infty$.
14. Choose a minimizing sequence $(u_k)_{k \ge 1}$ in $\mathcal{A}_{u_0}$ such that $E(u_k) \to \mu$ as $k \to \infty$.
15. Write $u_k = u_0 + v_k$ with $v_k \in H^1_0(D)$ for each $k \ge 1$.
16. For any indices $j, k \ge 1$, the midpoint $m_{jk} := \frac{1}{2}(u_j + u_k) = u_0 + \frac{1}{2}(v_j + v_k)$ belongs to $\mathcal{A}_{u_0}$ because $H^1_0(D)$ is a linear subspace, so $E(m_{jk}) \ge \mu$.
17. Applying the pointwise parallelogram identity $|\nabla u_j - \nabla u_k|^2 + |\nabla u_j + \nabla u_k|^2 = 2|\nabla u_j|^2 + 2|\nabla u_k|^2$ and integrating over $D$ gives $E(u_j - u_k) = 2E(u_j) + 2E(u_k) - 4E(m_{jk}) \le 2E(u_j) + 2E(u_k) - 4\mu$.
18. Letting $j, k \to \infty$, the right-hand side converges to $2\mu + 2\mu - 4\mu = 0$, so $E(v_j - v_k) = E(u_j - u_k) \to 0$.
19. Because $v_j - v_k \in H^1_0(D)$, step 12 gives $\|v_j - v_k\|_{H^1(D)}^2 \le 5 E(v_j - v_k) \to 0$ as $j, k \to \infty$.
20. Hence $(v_k)_{k \ge 1}$ is a Cauchy sequence in the Hilbert space $H^1(D)$.
21. By completeness of $H^1(D)$, there exists $v_* \in H^1(D)$ such that $\|v_k - v_*\|_{H^1(D)} \to 0$.
22. Because $H^1_0(D)$ is defined as the closure of $C_c^\infty(D)$ in $H^1(D)$, it is a closed subspace of $H^1(D)$, and hence $v_* \in H^1_0(D)$.
23. Set $u_* := u_0 + v_*$. By definition of $\mathcal{A}_{u_0}$, we have $u_* \in \mathcal{A}_{u_0}$.
24. Moreover, $\|u_k - u_*\|_{H^1(D)} = \|v_k - v_*\|_{H^1(D)} \to 0$, which implies $\|\nabla u_k - \nabla u_*\|_{L^2(D)} \to 0$.
25. By continuity of the $L^2$-norm, $E(u_*) = \|\nabla u_*\|_{L^2(D)}^2 = \lim_{k \to \infty} \|\nabla u_k\|_{L^2(D)}^2 = \lim_{k \to \infty} E(u_k) = \mu$.
26. Therefore $u_* \in \mathcal{A}_{u_0}$ achieves the global minimum of $E$ over $\mathcal{A}_{u_0}$.
27. Applying `weak-euler-lagrange-stationarity` to $u_*$ shows that $\iint_D \nabla u_* \cdot \nabla \varphi \, dx = 0$ for all $\varphi \in H^1_0(D)$ and that $u_*$ is the unique minimizer of $E$ in $\mathcal{A}_{u_0}$.
28. This completes the proof.
