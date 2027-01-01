+++
title = "Feasibility alternative for nonnegative linear systems"
kind = "claim"
deps = ["closed-convex-point-separation"]
+++

## Statement

Let $m, n \ge 1$ be integers, $A \in \mathbb{R}^{m \times n}$, and $b \in \mathbb{R}^m$. Then exactly one of the following holds:
1. there exists $x \in \mathbb{R}^n$ with $x \ge 0$ (entrywise) and $Ax = b$;
2. there exists $y \in \mathbb{R}^m$ with $A^T y \ge 0$ (entrywise) and $b^T y < 0$.

## Proof

1. First check that (1) and (2) cannot hold simultaneously: if $x \ge 0$ satisfies $Ax = b$ and $y \in \mathbb{R}^m$ satisfies $A^T y \ge 0$, then $b^T y = (Ax)^T y = x^T (A^T y) \ge 0$, contradicting $b^T y < 0$.
2. Now suppose (1) fails, and consider the finitely generated cone $K := \{Ax : x \in \mathbb{R}^n,\; x \ge 0\} \subseteq \mathbb{R}^m$, so $b \notin K$.
3. Observe that $K$ is nonempty ($0 = A \cdot 0 \in K$) and convex: for any $x_1, x_2 \ge 0$ and $\lambda \in [0, 1]$, $(1 - \lambda) x_1 + \lambda x_2 \ge 0$ and $A((1 - \lambda) x_1 + \lambda x_2) = (1 - \lambda) Ax_1 + \lambda Ax_2 \in K$.
4. Let us use the fact that the finitely generated cone $K = \{Ax : x \ge 0\}$ is a closed subset of $\mathbb{R}^m$ (the verification of closedness of $K$ is left to be filled in).
5. Applying `closed-convex-point-separation` to the nonempty closed convex set $K$ and the point $b \notin K$ produces $y \in \mathbb{R}^m$ and $\alpha \in \mathbb{R}$ such that $y^T b < \alpha \le y^T z$ for all $z \in K$.
6. Taking $z = 0 \in K$ gives $y^T b < \alpha \le 0$, so $b^T y < 0$.
7. For each column $a_j$ of $A$ ($1 \le j \le n$) and every scalar $t > 0$, we have $t a_j = A(t e_j) \in K$, so $\alpha \le y^T(t a_j) = t (a_j^T y)$.
8. Dividing by $t > 0$ gives $a_j^T y \ge \alpha / t$; letting $t \to +\infty$ forces $a_j^T y \ge 0$ for every $j = 1, \dots, n$, i.e., $A^T y \ge 0$.
9. Thus (2) holds whenever (1) fails, completing the proof.
