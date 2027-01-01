+++
title = "Uniformly Coercive Frozen-Time Energy Matrices"
kind = "claim"
deps = []
+++

## Statement
For each $t \ge 0$, the integral $P(t) := \int_0^\infty e^{s A(t)^T} e^{s A(t)}\,ds$ converges absolutely to the unique symmetric positive-definite solution of $A(t)^T P(t) + P(t) A(t) = -I$, and satisfies $c_1 I \preceq P(t) \preceq c_2 I$ with $c_1 := \frac{1}{2M}$ and $c_2 := \frac{K^2}{2\beta}$.

## Proof
For any fixed $t \ge 0$ and unit vector $v \in \mathbb{R}^n$, the semigroup bound gives $\int_0^\infty \|e^{s A(t)} v\|^2\,ds \le \int_0^\infty K^2 e^{-2\beta s}\,ds = \frac{K^2}{2\beta} = c_2$. Conversely, $\frac{d}{ds}\|e^{s A(t)} v\|^2 = 2 (e^{s A(t)} v)^T A(t) (e^{s A(t)} v) \ge -2M \|e^{s A(t)} v\|^2$ gives $\|e^{s A(t)} v\|^2 \ge e^{-2Ms}$, integrating to $v^T P(t) v \ge \frac{1}{2M} = c_1$. Integrating $\frac{d}{ds}(e^{s A(t)^T} e^{s A(t)}) = A(t)^T e^{s A(t)^T} e^{s A(t)} + e^{s A(t)^T} e^{s A(t)} A(t)$ over $[0, \infty)$ yields $A(t)^T P(t) + P(t) A(t) = -I$. Uniqueness holds because if $A(t)^T X + X A(t) = 0$, then $\frac{d}{ds}(e^{s A(t)^T} X e^{s A(t)}) = 0$, so $X = \lim_{s \to \infty} e^{s A(t)^T} X e^{s A(t)} = 0$.
