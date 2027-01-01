+++
title = "Local existence of continuously differentiable solutions for continuous right-hand sides"
kind = "claim"
deps = ["equicontinuous-uniform-subsequence"]
+++

## Statement

Let $a, b > 0$ and let $f : [0, a] \times [-b, b] \to \mathbb{R}$ be a continuous function. Put $M := \max_{(t, y) \in [0, a] \times [-b, b]} |f(t, y)|$, and define $h := a$ if $M = 0$ and $h := \min(a, b / M)$ if $M > 0$. Then there exists a function $x \in C^1([0, h]; \mathbb{R})$ taking values in $[-b, b]$ such that $x(0) = 0$ and $x'(t) = f(t, x(t))$ for all $t \in [0, h]$ (using one-sided derivatives at $0$ and $h$).

## Proof

1. If $M = 0$, then $f \equiv 0$ on $[0, a] \times [-b, b]$ and the constant function $x(t) \equiv 0$ satisfies $x(0) = 0$ and $x'(t) = 0 = f(t, 0)$ on $[0, a]$; assume henceforth that $M > 0$, so $0 < h \le \min(a, b/M)$ and $M h \le b$.
2. Observe that by the fundamental theorem of calculus, a continuous function $x : [0, h] \to [-b, b]$ is a $C^1$ solution of $x(0) = 0$, $x'(t) = f(t, x(t))$ on $[0, h]$ if and only if it satisfies the integral equation $x(t) = \int_0^t f(s, x(s))\,ds$ for all $t \in [0, h]$.
3. Consider the closed subset $\mathcal{K} := \{g \in C([0, h]; \mathbb{R}) : g(0) = 0,\; |g(t)| \le b \text{ for all } t \in [0, h]\}$ and the integral operator $(T g)(t) := \int_0^t f(s, g(s))\,ds$.
4. For any $g \in \mathcal{K}$ and $t \in [0, h]$, $|(T g)(t)| \le \int_0^t |f(s, g(s))|\,ds \le M t \le M h \le b$ and $(T g)(0) = 0$, so $T$ maps $\mathcal{K}$ into $\mathcal{K}$.
5. Define the successive iterates $x_0(t) \equiv 0$ and $x_{k+1} := T(x_k) \in \mathcal{K}$ for $k \ge 0$.
6. Note that because $f$ is only assumed continuous (not Lipschitz in $y$), the successive iterates $x_k$ are not guaranteed to contract or converge uniformly; constructing an equicontinuous approximate sequence whose uniform limit (via `equicontinuous-uniform-subsequence`) satisfies the integral equation of step 2 remains to be completed.
