+++
title = "Sequential compactness of closed bounded subsets of a complete metric space"
kind = "claim"
+++

## Statement

Let $(X, d)$ be a complete metric space, and let $K \subseteq X$ be a closed and bounded subset of $X$ (meaning $K$ is closed in $X$ and there exist $x_0 \in X$ and $R > 0$ such that $d(x, x_0) < R$ for every $x \in K$). Then $K$ is sequentially compact: every sequence $(x_n)_{n \ge 1}$ in $K$ admits a subsequence converging to a point in $K$.

## Proof

1. Let $(x_n)_{n \ge 1}$ be an arbitrary sequence of points in $K$.
2. We recursively construct a nested chain of infinite index sets $\mathbb{N} = I_0 \supseteq I_1 \supseteq I_2 \supseteq \dots$ such that for each $k \ge 1$, the points $\{x_n : n \in I_k\}$ lie inside a single open ball of radius $1/k$.
3. Start with $I_0 := \{1, 2, 3, \dots\}$, which is infinite.
4. For the recursive step at $k \ge 1$, assume an infinite set $I_{k-1} \subseteq \mathbb{N}$ has already been chosen.
5. Since $1/k > 0$ and because $K$ is bounded inside $B(x_0, R)$, there exist finitely many points $c_1, \dots, c_m \in K$ whose open balls of radius $1/k$ cover $K$: $K \subseteq \bigcup_{j=1}^{m} B(c_j, 1/k)$.
6. Therefore every index $n \in I_{k-1}$ belongs to at least one of the sets $J_j := \{n \in I_{k-1} : x_n \in B(c_j, 1/k)\}$ for $j \in \{1, \dots, m\}$.
7. Because $I_{k-1} = \bigcup_{j=1}^{m} J_j$ is infinite while $m$ is finite, the pigeonhole principle yields an index $j_k \in \{1, \dots, m\}$ such that $J_{j_k}$ is infinite.
8. Set $I_k := J_{j_k}$ and $y_k := c_{j_k}$; then $I_k \subseteq I_{k-1}$ is infinite and $d(x_n, y_k) < 1/k$ for all $n \in I_k$.
9. Now extract a strictly increasing sequence of indices $(n_k)_{k \ge 1}$ by choosing $n_1 \in I_1$ and, given $n_{k-1}$, picking $n_k \in I_k$ with $n_k > n_{k-1}$ (possible since $I_k$ is infinite).
10. We verify that the subsequence $(x_{n_k})_{k \ge 1}$ is Cauchy in $(X, d)$.
11. Fix $\varepsilon > 0$ and choose an integer $N \ge 1$ such that $2/N < \varepsilon$.
12. For any integers $p, q \ge N$, the nesting $I_p \subseteq I_N$ and $I_q \subseteq I_N$ ensures that both $n_p$ and $n_q$ belong to $I_N$.
13. By Step 8, both $x_{n_p}$ and $x_{n_q}$ lie in $B(y_N, 1/N)$, so the triangle inequality gives $d(x_{n_p}, x_{n_q}) \le d(x_{n_p}, y_N) + d(y_N, x_{n_q}) < \frac{1}{N} + \frac{1}{N} = \frac{2}{N} < \varepsilon$.
14. Hence $(x_{n_k})_{k \ge 1}$ is a Cauchy sequence in the complete metric space $(X, d)$.
15. By completeness of $(X, d)$, there exists a point $x \in X$ such that $\lim_{k \to \infty} x_{n_k} = x$.
16. Because every term $x_{n_k}$ lies in $K$ and $K$ is closed in $X$, the limit $x$ belongs to $K$.
17. Thus every sequence in $K$ has a convergent subsequence with limit in $K$, so $K$ is sequentially compact.
