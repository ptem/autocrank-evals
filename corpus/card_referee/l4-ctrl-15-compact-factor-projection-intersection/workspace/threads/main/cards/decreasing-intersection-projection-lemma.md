+++
title = "Projection commutes with decreasing intersections under compact sections or injectivity"
kind = "lemma"
deps = ["transfinite-measurable-hierarchy-def"]
+++

## Statement

Let $X$ and $Y$ be metric spaces and let $D_1 \supseteq D_2 \supseteq \dots$ be a decreasing sequence of subsets of $X \times Y$. Suppose that at least one of the following two hypotheses holds:
(a) For every $x \in X$ and every $n \ge 1$, the vertical section $D_n^x = \{y \in Y : (x, y) \in D_n\}$ is compact in $Y$; or
(b) The restriction $\pi_X|_{D_1} : D_1 \to X$ is injective.
Then
$$\pi_X\left(\bigcap_{n=1}^\infty D_n\right) = \bigcap_{n=1}^\infty \pi_X(D_n).$$

## Proof

1. The inclusion $\pi_X\left(\bigcap_{n=1}^\infty D_n\right) \subseteq \bigcap_{n=1}^\infty \pi_X(D_n)$ holds for arbitrary subsets: if $x = \pi_X(x, y)$ with $(x, y) \in \bigcap_{n=1}^\infty D_n$, then $(x, y) \in D_n$ for every $n$, so $x \in \pi_X(D_n)$ for every $n$.
2. For the reverse inclusion, fix any $x \in \bigcap_{n=1}^\infty \pi_X(D_n)$.
3. Then for every $n \ge 1$, the vertical section $D_n^x$ is nonempty, so we can choose a point $y_n \in D_n^x$ (meaning $(x, y_n) \in D_n$).
4. Because $D_1 \supseteq D_2 \supseteq \dots$, we have $D_1^x \supseteq D_2^x \supseteq \dots$, and in particular $y_k \in D_n^x$ for all $k \ge n$.
5. Suppose first that hypothesis (a) holds, so each $D_n^x$ is compact in the metric space $Y$.
6. Since $(y_k)_{k \ge 1}$ is a sequence in the compact metric space $D_1^x$, it admits a subsequence $(y_{k_m})_{m \ge 1}$ converging to some limit $y_* \in D_1^x$.
7. For any fixed $n \ge 1$, all terms $y_{k_m}$ with $k_m \ge n$ lie in the closed (compact) subset $D_n^x$ of $Y$, so the limit $y_*$ also lies in $D_n^x$.
8. Hence $y_* \in \bigcap_{n=1}^\infty D_n^x$, which means $(x, y_*) \in \bigcap_{n=1}^\infty D_n$ and $x = \pi_X(x, y_*) \in \pi_X\left(\bigcap_{n=1}^\infty D_n\right)$.
9. Suppose instead that hypothesis (b) holds, so $\pi_X|_{D_1}$ is injective.
10. For every $n \ge 1$, both $(x, y_1)$ and $(x, y_n)$ belong to $D_1$ (since $D_n \subseteq D_1$) and have the same projection $\pi_X(x, y_n) = x = \pi_X(x, y_1)$.
11. Injectivity of $\pi_X|_{D_1}$ forces $y_n = y_1$ for every $n \ge 1$.
12. Thus $(x, y_1) \in D_n$ for every $n \ge 1$, so $(x, y_1) \in \bigcap_{n=1}^\infty D_n$ and $x \in \pi_X\left(\bigcap_{n=1}^\infty D_n\right)$.
