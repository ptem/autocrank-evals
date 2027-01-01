+++
title = "Energy Matrix for Autonomous Exponentially Decaying Systems"
kind = "claim"
deps = []
+++

## Statement
Let $A \in \mathbb{R}^{n \times n}$ satisfy $\|A\|_2 \le M$ and $\|e^{sA}\|_2 \le K e^{-\beta s}$ for all $s \ge 0$, with $M, K, \beta > 0$. Then $P := \int_0^\infty e^{s A^T} e^{s A}\,ds$ converges absolutely to the unique symmetric positive-definite matrix solving $A^T P + P A = -I$, and satisfies $\frac{1}{2M} I \preceq P \preceq \frac{K^2}{2\beta} I$.

## Proof
Since $\|e^{sA^T} e^{sA}\|_2 \le K^2 e^{-2\beta s}$, the integral converges absolutely and satisfies $v^T P v = \int_0^\infty \|e^{sA} v\|^2\,ds \le \frac{K^2}{2\beta} \|v\|^2$. For the lower bound, $\frac{d}{ds}\|e^{sA} v\|^2 = 2 (e^{sA} v)^T A (e^{sA} v) \ge -2M \|e^{sA} v\|^2$ gives $\|e^{sA} v\|^2 \ge e^{-2Ms}\|v\|^2$, integrating to $v^T P v \ge \frac{1}{2M}\|v\|^2$. Integrating $\frac{d}{ds}(e^{sA^T} e^{sA}) = A^T e^{sA^T} e^{sA} + e^{sA^T} e^{sA} A$ over $[0, \infty)$ yields $A^T P + P A = -I$. Uniqueness holds because if $A^T X + X A = 0$, then $\frac{d}{ds}(e^{s A^T} X e^{s A}) = 0$, so $X = \lim_{s \to \infty} e^{s A^T} X e^{s A} = 0$.
