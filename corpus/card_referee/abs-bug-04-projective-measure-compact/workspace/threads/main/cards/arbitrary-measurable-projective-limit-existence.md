+++
title = "Countable additivity of consistent projective families on arbitrary measurable spaces"
kind = "claim"
sources = ["ref-pr#premeasure-ext"]
+++

## Statement

Let $((X_k, \mathcal{A}_k))_{k \ge 1}$ be an arbitrary sequence of measurable spaces (with no topological or standard-space assumptions). For each $n \ge 1$, let $\mu_n$ be a probability measure on $\left(\prod_{k=1}^n X_k, \bigotimes_{k=1}^n \mathcal{A}_k\right)$ such that the family $(\mu_n)_{n \ge 1}$ is consistent: $\mu_{n+1}(B \times X_{n+1}) = \mu_n(B)$ for every $n \ge 1$ and $B \in \bigotimes_{k=1}^n \mathcal{A}_k$. Then there exists a countably additive probability measure $\mu$ on $\left(\prod_{k=1}^\infty X_k, \bigotimes_{k=1}^\infty \mathcal{A}_k\right)$ whose projection to $\prod_{k=1}^n X_k$ equals $\mu_n$ for every $n \ge 1$.

## Proof

1. Let $\Omega := \prod_{k=1}^\infty X_k$ and let $\mathcal{C}$ be the algebra of finite-dimensional cylinder sets $C = B \times \prod_{k > n} X_k$ ($n \ge 1$, $B \in \bigotimes_{k=1}^n \mathcal{A}_k$). By consistency of $(\mu_n)_{n \ge 1}$, setting $\mu_0(C) := \mu_n(B)$ defines a well-defined finitely additive probability set function on $\mathcal{C}$.
2. By Proposition 1.1 of `ref-pr#premeasure-ext`, $\mu_0$ extends to a countably additive probability measure on $\sigma(\mathcal{C}) = \bigotimes_{k=1}^\infty \mathcal{A}_k$ if and only if for every decreasing sequence $(C_m)_{m \ge 1}$ in $\mathcal{C}$ with $\inf_{m \ge 1} \mu_0(C_m) > 0$, we have $\bigcap_{m=1}^\infty C_m \ne \emptyset$.
3. Suppose $(C_m)_{m \ge 1}$ is a decreasing sequence of cylinder sets with $\mu_0(C_m) \ge \varepsilon > 0$ for all $m \ge 1$, where $C_m = B_m \times \prod_{k > n_m} X_k$ ($n_1 < n_2 < \dots$). For each $m$, let $P_m^{(1)} := \{x_1 \in X_1 : \exists (x_2, \dots, x_{n_m}) \text{ with } (x_1, \dots, x_{n_m}) \in B_m\}$ be the projection of $B_m$ onto $X_1$. Then $P_1^{(1)} \supseteq P_2^{(1)} \supseteq \dots$ and every $P_m^{(1)}$ is nonempty with outer $\mu_1$-measure at least $\varepsilon > 0$.
4. Because $(P_m^{(1)})_{m \ge 1}$ is a decreasing sequence of sets in $X_1$ whose outer $\mu_1$-measures are uniformly bounded below by $\varepsilon > 0$, their intersection $\bigcap_{m=1}^\infty P_m^{(1)}$ is nonempty, so we may choose $x_1^* \in \bigcap_{m=1}^\infty P_m^{(1)}$. Repeating this coordinate-selection argument inductively on the slices at $(x_1^*, \dots, x_r^*)$ yields a sequence $x^* = (x_1^*, x_2^*, \dots) \in \bigcap_{m=1}^\infty C_m$, proving $\bigcap_{m=1}^\infty C_m \ne \emptyset$.
