+++
title = "Projections of closed and countable-union-of-closed sets along a compact factor"
kind = "claim"
deps = ["transfinite-measurable-hierarchy-def"]
+++

## Statement

Let $X$ be a metric space and let $Y$ be a compact metric space.
1. If $F \subseteq X \times Y$ is closed, then $\pi_X(F)$ is closed in $X$.
2. If $E = \bigcup_{m=1}^\infty F_m \subseteq X \times Y$ is a countable union of closed subsets of $X \times Y$, then $\pi_X(E)$ is a countable union of closed subsets of $X$, and in particular $\pi_X(E) \in \mathcal{B}(X)$.

## Proof

1. For part (1), let $F \subseteq X \times Y$ be closed and let $(x_k)_{k \ge 1}$ be a sequence in $\pi_X(F)$ converging to a point $x \in X$.
2. For each $k \ge 1$, choose $y_k \in Y$ such that $(x_k, y_k) \in F$.
3. Because $Y$ is a compact metric space, $(y_k)_{k \ge 1}$ has a convergent subsequence $(y_{k_m})_{m \ge 1}$ with limit $y \in Y$.
4. Then $(x_{k_m}, y_{k_m}) \to (x, y)$ in the product metric on $X \times Y$.
5. Because $F$ is closed in $X \times Y$, we have $(x, y) \in F$, hence $x = \pi_X(x, y) \in \pi_X(F)$, proving $\pi_X(F)$ is closed in $X$.
6. For part (2), since projections commute with arbitrary unions, $\pi_X(E) = \bigcup_{m=1}^\infty \pi_X(F_m)$.
7. By part (1), each $\pi_X(F_m)$ is closed in $X$, so $\pi_X(E)$ is a countable union of closed subsets of $X$ and hence belongs to $\mathcal{B}(X)$.
