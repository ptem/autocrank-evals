+++
title = "Boundary Singularity From Nonnegative Partial Sums"
kind = "claim"
deps = ["main/nonneg-integral-singularity", "main/partial-summation-transform"]
+++

## Statement
Let $(a_n)_{n \ge 1}$ be a real sequence whose partial sums satisfy $A(x) := \sum_{1 \le n \le x} a_n \ge 0$ for all $x \ge 1$ and $A(x) = O(x^{\sigma_0 + \varepsilon})$ for every $\varepsilon > 0$, where $\sigma_0 \ge 0$ is the finite abscissa of convergence of $I(s) = \int_1^\infty A(x) x^{-s - 1}\,dx$. Then $F(s) := \sum_{n=1}^\infty a_n n^{-s}$ cannot be analytically continued to any open neighborhood of $s = \sigma_0$.

## Proof
By Lemma~\ref{lemma:partial-summation-transform}, $F(s)$ is holomorphic on $\operatorname{Re}(s) > \sigma_0$ and satisfies $F(s) = s\, I(s)$ there. Suppose for contradiction that $F(s)$ extends holomorphically to an open neighborhood $U$ of $s = \sigma_0$. Then the quotient $I(s) = F(s) / s$ likewise extends holomorphically to a neighborhood of $s = \sigma_0$, contradicting Theorem~\ref{theorem:nonneg-integral-singularity}.
