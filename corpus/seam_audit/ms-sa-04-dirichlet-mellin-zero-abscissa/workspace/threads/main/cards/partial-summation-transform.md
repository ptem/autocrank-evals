+++
title = "Integral Representation via Partial Summation"
kind = "claim"
deps = []
+++

## Statement
Let $(a_n)_{n \ge 1}$ be a real sequence with partial sums $A(x) := \sum_{1 \le n \le x} a_n$. Suppose $I(s) = \int_1^\infty A(x) x^{-s - 1}\,dx$ converges for $\operatorname{Re}(s) > \sigma_0 \ge 0$ and $A(x) = O(x^{\sigma_0 + \varepsilon})$ for every $\varepsilon > 0$. Then $F(s) := \sum_{n=1}^\infty a_n n^{-s}$ converges for $\operatorname{Re}(s) > \sigma_0$ and satisfies $F(s) = s\, I(s)$ on the half-plane $\operatorname{Re}(s) > \sigma_0$.

## Proof
For $N \ge 1$ and $\operatorname{Re}(s) > \sigma_0$, summation by parts yields $\sum_{n=1}^N a_n n^{-s} = A(N) N^{-s} + s \int_1^N A(x) x^{-s - 1}\,dx$. Since $\operatorname{Re}(s) > \sigma_0 \ge 0$, picking $0 < \varepsilon < \operatorname{Re}(s) - \sigma_0$ gives $A(N) N^{-s} = O(N^{\sigma_0 + \varepsilon - \operatorname{Re}(s)}) \to 0$ as $N \to \infty$, yielding $F(s) = s\, I(s)$.
