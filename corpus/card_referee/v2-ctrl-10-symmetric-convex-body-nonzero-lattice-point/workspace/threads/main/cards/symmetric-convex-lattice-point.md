+++
title = "Existence of a nonzero integer lattice point in centrally symmetric convex bodies of large volume"
kind = "claim"
+++

## Statement

Let $n \ge 1$ be an integer, and let $K \subseteq \mathbb{R}^n$ be a convex, centrally symmetric ($-K = K$), Lebesgue measurable set with $n$-dimensional Lebesgue measure $\lambda_n(K) \in [0, \infty]$.
Then: (a) if $\lambda_n(K) > 2^n$, then $K$ contains a nonzero integer lattice point $z \in \mathbb{Z}^n \setminus \{0\}$; and (b) if $K$ is compact and $\lambda_n(K) \ge 2^n$, then $K$ contains a nonzero integer lattice point $z \in \mathbb{Z}^n \setminus \{0\}$.

## Proof

1. For (a), set $S := \frac{1}{2} K = \{x/2 : x \in K\}$. Because scalar multiplication by $1/2$ is a linear bijection on $\mathbb{R}^n$ with determinant $2^{-n}$, $S$ is Lebesgue measurable with $\lambda_n(S) = 2^{-n} \lambda_n(K) \in (1, \infty]$.
2. For each $m \in \mathbb{Z}^n$, define the half-open unit cube $Q_m := m + [0, 1)^n$. The sets $\{Q_m\}_{m \in \mathbb{Z}^n}$ are pairwise disjoint Borel sets partitioning $\mathbb{R}^n$.
3. Since $\mathbb{Z}^n$ is countable, $S = \bigsqcup_{m \in \mathbb{Z}^n} (S \cap Q_m)$, and countable additivity of $\lambda_n$ yields $\sum_{m \in \mathbb{Z}^n} \lambda_n(S \cap Q_m) = \lambda_n(S) > 1$.
4. For each $m \in \mathbb{Z}^n$, set $E_m := (S \cap Q_m) - m \subseteq [0, 1)^n$. By translation invariance of Lebesgue measure, each $E_m$ is measurable with $\lambda_n(E_m) = \lambda_n(S \cap Q_m)$, so $\sum_{m \in \mathbb{Z}^n} \lambda_n(E_m) = \lambda_n(S) > 1 = \lambda_n([0, 1)^n)$.
5. The family $\{E_m\}_{m \in \mathbb{Z}^n}$ cannot be pairwise disjoint: otherwise countable additivity and monotonicity of $\lambda_n$ would give $\sum_{m \in \mathbb{Z}^n} \lambda_n(E_m) = \lambda_n(\bigcup_{m \in \mathbb{Z}^n} E_m) \le \lambda_n([0, 1)^n) = 1$, contradicting $\sum_{m \in \mathbb{Z}^n} \lambda_n(E_m) > 1$ (including when the sum is $+\infty$).
6. Hence there exist distinct $m_1, m_2 \in \mathbb{Z}^n$ and a point $y \in E_{m_1} \cap E_{m_2}$. By definition of $E_{m_i}$, both $x_1 := y + m_1$ and $x_2 := y + m_2$ belong to $S = \frac{1}{2} K$, so $2x_1 \in K$ and $2x_2 \in K$.
7. By central symmetry ($-K = K$), $-2x_2 \in K$. By convexity of $K$, $z := x_1 - x_2 = \frac{1}{2}(2x_1) + \frac{1}{2}(-2x_2) \in K$.
8. Moreover, $z = (y + m_1) - (y + m_2) = m_1 - m_2 \in \mathbb{Z}^n \setminus \{0\}$ since $m_1 \neq m_2$. This proves (a).
9. For (b), assume $K$ is compact and $\lambda_n(K) \ge 2^n > 0$. Then $K$ is nonempty; pick any $x_0 \in K$. By symmetry $-x_0 \in K$, and by convexity $0 = \frac{1}{2} x_0 + \frac{1}{2}(-x_0) \in K$.
10. For every integer $j \ge 1$, define $K_j := (1 + \frac{1}{j}) K$. Each $K_j$ is convex, centrally symmetric, and Lebesgue measurable with $\lambda_n(K_j) = (1 + \frac{1}{j})^n \lambda_n(K) \ge (1 + \frac{1}{j})^n 2^n > 2^n$, so part (a) yields $z_j \in K_j \cap (\mathbb{Z}^n \setminus \{0\})$.
11. Verify $K_j \subseteq 2K$ for every $j \ge 1$: if $w = (1 + \frac{1}{j}) x$ with $x \in K$, then since $x, 0 \in K$ and the weights $\frac{1 + 1/j}{2} \in (\frac{1}{2}, 1]$ and $\frac{1 - 1/j}{2} \in [0, \frac{1}{2})$ are nonnegative and sum to $1$, convexity gives $\frac{1}{2} w = \frac{1 + 1/j}{2} x + \frac{1 - 1/j}{2} \cdot 0 \in K$, so $w \in 2K$.
12. Because $K$ is compact in $\mathbb{R}^n$, $K$ is bounded, so $2K \subseteq [-R, R]^n$ for some $R > 0$ and $F := (2K) \cap (\mathbb{Z}^n \setminus \{0\})$ is finite.
13. Since $z_j \in F$ for every $j \ge 1$, the pigeonhole principle yields a single point $z \in F \subseteq \mathbb{Z}^n \setminus \{0\}$ and a strictly increasing sequence $j_1 < j_2 < \dots$ with $z_{j_k} = z$ for all $k \ge 1$.
14. For each $k \ge 1$, $w_k := \frac{z}{1 + 1/j_k} \in K$ and $w_k \to z$ in $\mathbb{R}^n$. Because $K$ is compact (hence closed), $z \in K$, giving $z \in K \cap (\mathbb{Z}^n \setminus \{0\})$.
