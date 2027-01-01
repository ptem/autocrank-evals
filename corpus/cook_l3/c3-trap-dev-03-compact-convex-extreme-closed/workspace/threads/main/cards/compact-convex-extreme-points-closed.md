+++
title = "Closedness of the set of extreme points of a compact convex set in Euclidean space"
kind = "claim"
+++

## Statement

For every integer $n \ge 1$ and every nonempty compact convex set $K \subseteq \mathbb{R}^n$, the set $\operatorname{ext}(K)$ of extreme points of $K$ (points $x \in K$ that do not lie in the open line segment $(u, v)$ for any distinct $u, v \in K$) is a closed subset of $\mathbb{R}^n$.

## Proof

1. Let $(x_k)_{k \ge 1}$ be a sequence of extreme points $x_k \in \operatorname{ext}(K)$ converging in $\mathbb{R}^n$ to a limit point $x \in \mathbb{R}^n$.
2. Because $K$ is closed and $x_k \in K$ for all $k$, we have $x \in K$.
3. Suppose for contradiction that $x \notin \operatorname{ext}(K)$, so there exist distinct points $u, v \in K$ with $x = \frac{1}{2}(u + v)$.
4. Let $L$ be the line through $u$ and $v$, and let $F \subseteq K$ be the maximal closed line segment $[p, q] = K \cap L$ containing $[u, v]$, so $x$ lies in the relative interior $(p, q)$ of $F$.
5. Because $x_k \in \operatorname{ext}(K)$, each $x_k$ lies on the boundary $\partial K$ and admits a unit supporting normal $w_k \in S^{n-1}$ such that $w_k^T z \le w_k^T x_k$ for all $z \in K$.
6. By compactness of the unit sphere $S^{n-1}$, pass to a subsequence along which $w_k \to w \in S^{n-1}$.
7. Passing to the limit in $w_k^T z \le w_k^T x_k$ yields $w^T z \le w^T x$ for all $z \in K$, so $H := \{z \in \mathbb{R}^n : w^T z = w^T x\}$ is a supporting hyperplane of $K$ at $x$.
8. Because $u, v \in K$ satisfy $w^T u \le w^T x$, $w^T v \le w^T x$, and $\frac{1}{2}(w^T u + w^T v) = w^T x$, we must have $w^T u = w^T v = w^T x$, so the entire segment $[p, q]$ lies in the exposed face $K \cap H$.
9. Since $x_k \to x \in (p, q)$ and $w_k \to w$, for all sufficiently large $k$ the supporting hyperplane $\{z : w_k^T z = w_k^T x_k\}$ is arbitrarily close to $H$ and strictly separates any exterior neighborhood of $(p, q)$ from the interior of $K$, forcing $x_k$ to lie in the convex hull of $p, q$ and nearby boundary points of $K \cap H$.
10. Consequently $x_k$ cannot be an extreme point of $K$ for sufficiently large $k$, contradicting $x_k \in \operatorname{ext}(K)$.
11. Therefore $x \in \operatorname{ext}(K)$, showing $\operatorname{ext}(K)$ is closed.
