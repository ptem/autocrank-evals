+++
title = "Measurability of coordinate projections of measurable subsets of a compact product"
kind = "claim"
deps = ["transfinite-measurable-hierarchy-def", "decreasing-intersection-projection-lemma", "compact-factor-closed-projection"]
+++

## Statement

Let $X$ and $Y$ be compact metric spaces. Then for every subset $E \in \mathcal{B}(X \times Y)$, its first-coordinate projection $\pi_X(E)$ belongs to $\mathcal{B}(X)$.

## Proof

1. By the transfinite hierarchy characterization in `transfinite-measurable-hierarchy-def`, we have $\mathcal{B}(X \times Y) = \bigcup_{1 \le \alpha < \omega_1} \mathbf{\Pi}^0_\alpha(X \times Y) = \bigcup_{1 \le \alpha < \omega_1} \mathbf{\Sigma}^0_\alpha(X \times Y)$.
2. We prove by transfinite induction on the countable ordinal $\alpha \in [1, \omega_1)$ the statement $P(\alpha)$: for every subset $E \in \mathbf{\Pi}^0_\alpha(X \times Y) \cup \mathbf{\Sigma}^0_\alpha(X \times Y)$, the projection $\pi_X(E)$ lies in $\mathcal{B}(X)$.
3. Consider first the base case $\alpha = 1$.
4. If $E \in \mathbf{\Pi}^0_1(X \times Y)$, then $E$ is closed in $X \times Y$.
5. Because $Y$ is a compact metric space, part (1) of `compact-factor-closed-projection` implies that $\pi_X(E)$ is closed in $X$, so $\pi_X(E) \in \mathbf{\Pi}^0_1(X) \subseteq \mathcal{B}(X)$.
6. If instead $E \in \mathbf{\Sigma}^0_1(X \times Y)$, then $E$ is open in the metric space $X \times Y$.
7. If $E = X \times Y$ or $E = \emptyset$, then $\pi_X(E)$ is $X$ or $\emptyset$ (since if $Y = \emptyset$ then $X \times Y = \emptyset$), which lies in $\mathcal{B}(X)$.
8. Otherwise $X \times Y \setminus E$ is nonempty and closed, so $E = \bigcup_{m=1}^\infty F_m$ where $F_m := \{z \in X \times Y : \operatorname{dist}(z, X \times Y \setminus E) \ge 1/m\}$ is closed in $X \times Y$.
9. By part (2) of `compact-factor-closed-projection`, $\pi_X(E) = \bigcup_{m=1}^\infty \pi_X(F_m)$ is a countable union of closed subsets of $X$, hence $\pi_X(E) \in \mathcal{B}(X)$.
10. This establishes the base case $P(1)$.
11. Now fix a countable ordinal $\alpha$ with $1 < \alpha < \omega_1$, and assume the induction hypothesis that $P(\beta)$ holds for every ordinal $1 \le \beta < \alpha$.
12. First let $E \in \mathbf{\Sigma}^0_\alpha(X \times Y)$.
13. By definition of $\mathbf{\Sigma}^0_\alpha(X \times Y)$, write $E = \bigcup_{n=1}^\infty E_n$ where each $E_n$ belongs to $\mathbf{\Pi}^0_{\beta_n}(X \times Y)$ for some ordinal $1 \le \beta_n < \alpha$.
14. By the induction hypothesis $P(\beta_n)$, each projection $\pi_X(E_n)$ lies in $\mathcal{B}(X)$.
15. Because direct image commutes with unions, $\pi_X(E) = \pi_X\left(\bigcup_{n=1}^\infty E_n\right) = \bigcup_{n=1}^\infty \pi_X(E_n)$.
16. Since $\mathcal{B}(X)$ is a $\sigma$-algebra, it is closed under countable unions, so $\pi_X(E) \in \mathcal{B}(X)$.
17. Next let $E \in \mathbf{\Pi}^0_\alpha(X \times Y)$.
18. By definition of $\mathbf{\Pi}^0_\alpha(X \times Y)$, write $E = \bigcap_{n=1}^\infty E_n$ where each $E_n$ belongs to $\mathbf{\Sigma}^0_{\beta_n}(X \times Y)$ for some ordinal $1 \le \beta_n < \alpha$.
19. Replace $(E_n)_{n \ge 1}$ by the finite partial intersections $D_n := \bigcap_{j=1}^n E_j$ for each $n \ge 1$.
20. Observe that $D_1 \supseteq D_2 \supseteq \dots$ is a decreasing sequence of subsets of $X \times Y$ with $\bigcap_{n=1}^\infty D_n = \bigcap_{n=1}^\infty E_n = E$.
21. For each fixed $n \ge 1$, set $\gamma_n := \max\{\beta_1, \dots, \beta_n\} < \alpha$. Because $\mathbf{\Sigma}^0_{\beta_j}(X \times Y) \subseteq \mathbf{\Sigma}^0_{\gamma_n}(X \times Y)$ for $1 \le j \le n$, and each $\mathbf{\Sigma}^0_\gamma(X \times Y)$ is closed under finite intersections (as finite intersections distribute over countable unions and $\bigcup_{\delta < \gamma} \mathbf{\Pi}^0_\delta$ is closed under finite intersections), we have $D_n \in \mathbf{\Sigma}^0_{\gamma_n}(X \times Y)$.
22. Applying the induction hypothesis $P(\gamma_n)$ gives $\pi_X(D_n) \in \mathcal{B}(X)$ for every $n \ge 1$.
23. Because $Y$ is a compact metric space and $(D_n)_{n \ge 1}$ is a decreasing sequence of measurable subsets of $X \times Y$, applying part (a) of `decreasing-intersection-projection-lemma` yields $\pi_X(E) = \pi_X\left(\bigcap_{n=1}^\infty D_n\right) = \bigcap_{n=1}^\infty \pi_X(D_n).$
24. Since $\pi_X(D_n) \in \mathcal{B}(X)$ for every $n \ge 1$ and $\mathcal{B}(X)$ is closed under countable intersections, it follows that $\pi_X(E) \in \mathcal{B}(X)$.
25. Combining steps 12–16 and steps 17–24 establishes $P(\alpha)$.
26. By transfinite induction, $P(\alpha)$ holds for every countable ordinal $1 \le \alpha < \omega_1$.
27. Given an arbitrary $E \in \mathcal{B}(X \times Y)$, step 1 furnishes some $\alpha < \omega_1$ with $E \in \mathbf{\Pi}^0_\alpha(X \times Y)$, and $P(\alpha)$ yields $\pi_X(E) \in \mathcal{B}(X)$.
