+++
title = "Strict hyperplane separation of a point from a nonempty closed convex set"
kind = "claim"
+++

## Statement

Let $m \ge 1$, let $K \subseteq \mathbb{R}^m$ be a nonempty, closed, convex subset, and let $b \in \mathbb{R}^m \setminus K$. Then there exist $y \in \mathbb{R}^m$ and $\alpha \in \mathbb{R}$ such that $y^T b < \alpha \le y^T z$ for all $z \in K$.

## Proof

1. Pick any point $z_0 \in K$ and set $R := \|b - z_0\|_2 > 0$. The intersection $K_0 := K \cap \overline{B(b, R)}$ is nonempty (containing $z_0$), closed, and bounded, hence compact in $\mathbb{R}^m$.
2. Because $z \mapsto \|z - b\|_2^2$ is continuous on the compact set $K_0$, it attains a minimum at some $p \in K_0$, and for any $z \in K \setminus K_0$ we have $\|z - b\|_2 > R \ge \|p - b\|_2$, so $p$ minimizes $\|z - b\|_2^2$ over all of $K$.
3. Because $b \notin K$ and $p \in K$, the vector $y := p - b \in \mathbb{R}^m$ is nonzero, so $\|y\|_2^2 > 0$.
4. Fix any $z \in K$ and any $t \in (0, 1]$. By convexity of $K$, $(1 - t)p + tz = p + t(z - p) \in K$, so optimality of $p$ gives $\|p - b\|_2^2 \le \|p - b + t(z - p)\|_2^2 = \|p - b\|_2^2 + 2t y^T(z - p) + t^2 \|z - p\|_2^2$.
5. Subtracting $\|p - b\|_2^2$, dividing by $t > 0$, and letting $t \to 0^+$ yields $y^T(z - p) \ge 0$, i.e., $y^T z \ge y^T p$ for all $z \in K$.
6. On the other hand, $y^T p - y^T b = y^T(p - b) = \|y\|_2^2 > 0$, so setting $\alpha := y^T p$ gives $y^T b < \alpha \le y^T z$ for all $z \in K$.
