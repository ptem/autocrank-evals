+++
title = "Measurability of injective projections of measurable subsets inside a sigma-compact domain"
kind = "claim"
deps = ["transfinite-measurable-hierarchy-def", "decreasing-intersection-projection-lemma", "compact-factor-closed-projection"]
+++

## Statement

Let $X$ and $Y$ be compact metric spaces, and let $K = \bigcup_{m=1}^\infty K_m \subseteq X \times Y$ be a countable union of closed subsets $K_m \subseteq X \times Y$ such that the restriction $\pi_X|_K : K \to X$ is injective. Then for every subset $E \in \mathcal{B}(X \times Y)$ with $E \subseteq K$, its first-coordinate projection $\pi_X(E)$ belongs to $\mathcal{B}(X)$.

## Proof

1. Because $E \subseteq K = \bigcup_{m=1}^\infty K_m$, we have $E = \bigcup_{m=1}^\infty (E \cap K_m)$ and therefore $\pi_X(E) = \bigcup_{m=1}^\infty \pi_X(E \cap K_m)$.
2. Since $\mathcal{B}(X)$ is closed under countable unions, it suffices to fix a single index $m \ge 1$ and prove that $\pi_X(E \cap K_m) \in \mathcal{B}(X)$ for every $E \in \mathcal{B}(X \times Y)$.
3. By `transfinite-measurable-hierarchy-def`, $\mathcal{B}(X \times Y) = \bigcup_{1 \le \alpha < \omega_1} \mathbf{\Pi}^0_\alpha(X \times Y) = \bigcup_{1 \le \alpha < \omega_1} \mathbf{\Sigma}^0_\alpha(X \times Y)$.
4. We prove by transfinite induction on the countable ordinal $\alpha \in [1, \omega_1)$ the statement $P(\alpha)$: for every $E \in \mathbf{\Pi}^0_\alpha(X \times Y) \cup \mathbf{\Sigma}^0_\alpha(X \times Y)$, we have $\pi_X(E \cap K_m) \in \mathcal{B}(X)$.
5. Consider first the base case $\alpha = 1$.
6. If $E \in \mathbf{\Pi}^0_1(X \times Y)$, then $E$ is closed in $X \times Y$, so $E \cap K_m$ is also closed in $X \times Y$.
7. Because $Y$ is a compact metric space, part (1) of `compact-factor-closed-projection` implies that $\pi_X(E \cap K_m)$ is closed in $X$, so $\pi_X(E \cap K_m) \in \mathbf{\Pi}^0_1(X) \subseteq \mathcal{B}(X)$.
8. If instead $E \in \mathbf{\Sigma}^0_1(X \times Y)$, then $E$ is open in $X \times Y$. If $E = X \times Y$ or $E = \emptyset$, then $E \cap K_m$ is $K_m$ or $\emptyset$ (both closed), so part (1) of `compact-factor-closed-projection` yields $\pi_X(E \cap K_m) \in \mathcal{B}(X)$.
9. Otherwise $X \times Y \setminus E$ is nonempty and closed, so $E = \bigcup_{r=1}^\infty F_r$ where $F_r := \{z \in X \times Y : \operatorname{dist}(z, X \times Y \setminus E) \ge 1/r\}$ is closed, whence $E \cap K_m = \bigcup_{r=1}^\infty (F_r \cap K_m)$ is a countable union of closed subsets of $X \times Y$.
10. By part (2) of `compact-factor-closed-projection`, $\pi_X(E \cap K_m)$ is a countable union of closed subsets of $X$, hence $\pi_X(E \cap K_m) \in \mathcal{B}(X)$, completing $P(1)$.
11. Note next by transfinite induction on $\gamma \in [1, \omega_1)$ that both $\mathbf{\Pi}^0_\gamma(X \times Y)$ and $\mathbf{\Sigma}^0_\gamma(X \times Y)$ are closed under finite intersections: this holds at $\gamma = 1$ for closed and open sets; for $\gamma > 1$, a finite intersection of countable intersections of sets in $\bigcup_{\delta < \gamma} \mathbf{\Sigma}^0_\delta$ is again a countable intersection of sets in $\bigcup_{\delta < \gamma} \mathbf{\Sigma}^0_\delta$, while for $A = \bigcup_p A_p$ and $B = \bigcup_q B_q$ with $A_p \in \mathbf{\Pi}^0_{\delta_p}$ and $B_q \in \mathbf{\Pi}^0_{\eta_q}$ ($\delta_p, \eta_q < \gamma$), each $A_p \cap B_q \in \mathbf{\Pi}^0_{\max(\delta_p, \eta_q)}$ by the induction hypothesis and monotonicity of $\mathbf{\Pi}^0_\beta$, so $A \cap B = \bigcup_{p,q} (A_p \cap B_q) \in \mathbf{\Sigma}^0_\gamma(X \times Y)$.
12. Now fix a countable ordinal $\alpha$ with $1 < \alpha < \omega_1$, and assume the induction hypothesis that $P(\beta)$ holds for every ordinal $1 \le \beta < \alpha$.
13. First let $E \in \mathbf{\Sigma}^0_\alpha(X \times Y)$ and write $E = \bigcup_{n=1}^\infty E_n$ with each $E_n \in \mathbf{\Pi}^0_{\beta_n}(X \times Y)$ for some $1 \le \beta_n < \alpha$.
14. By the induction hypothesis $P(\beta_n)$, each projection $\pi_X(E_n \cap K_m)$ lies in $\mathcal{B}(X)$.
15. Because direct image commutes with unions, $\pi_X(E \cap K_m) = \pi_X\left(\bigcup_{n=1}^\infty (E_n \cap K_m)\right) = \bigcup_{n=1}^\infty \pi_X(E_n \cap K_m) \in \mathcal{B}(X)$.
16. Next let $E \in \mathbf{\Pi}^0_\alpha(X \times Y)$ and write $E = \bigcap_{n=1}^\infty E_n$ with each $E_n \in \mathbf{\Sigma}^0_{\beta_n}(X \times Y)$ for some $1 \le \beta_n < \alpha$.
17. Form the partial intersections $H_n := \bigcap_{j=1}^n E_j$ and set $D_n := H_n \cap K_m$ for each $n \ge 1$.
18. Observe that $D_1 \supseteq D_2 \supseteq \dots$ is a decreasing sequence of subsets of $K_m \subseteq K$ with $\bigcap_{n=1}^\infty D_n = \left(\bigcap_{n=1}^\infty E_n\right) \cap K_m = E \cap K_m$.
19. For each $n \ge 1$, set $\gamma_n := \max\{\beta_1, \dots, \beta_n\} < \alpha$; by monotonicity of $\mathbf{\Sigma}^0_\beta$ and step 11, $H_n = \bigcap_{j=1}^n E_j \in \mathbf{\Sigma}^0_{\gamma_n}(X \times Y)$.
20. Applying the induction hypothesis $P(\gamma_n)$ to $H_n$ yields $\pi_X(D_n) = \pi_X(H_n \cap K_m) \in \mathcal{B}(X)$ for every $n \ge 1$.
21. Because $D_1 \subseteq K_m \subseteq K$ and $\pi_X|_K$ is injective by hypothesis, the restriction $\pi_X|_{D_1}$ is injective.
22. Therefore hypothesis (b) of `decreasing-intersection-projection-lemma` applies to $(D_n)_{n \ge 1}$ and gives $\pi_X(E \cap K_m) = \pi_X\left(\bigcap_{n=1}^\infty D_n\right) = \bigcap_{n=1}^\infty \pi_X(D_n).$
23. Since $\pi_X(D_n) \in \mathcal{B}(X)$ for every $n \ge 1$ and $\mathcal{B}(X)$ is closed under countable intersections, we conclude $\pi_X(E \cap K_m) \in \mathcal{B}(X)$.
24. Combining steps 13–15 and steps 16–23 establishes $P(\alpha)$, so by transfinite induction $P(\alpha)$ holds for all $1 \le \alpha < \omega_1$.
25. Given $E \in \mathcal{B}(X \times Y)$ with $E \subseteq K$, choosing $\alpha < \omega_1$ with $E \in \mathbf{\Pi}^0_\alpha(X \times Y)$ gives $\pi_X(E \cap K_m) \in \mathcal{B}(X)$ for every $m \ge 1$, and step 1 yields $\pi_X(E) = \bigcup_{m=1}^\infty \pi_X(E \cap K_m) \in \mathcal{B}(X)$.
