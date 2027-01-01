+++
title = "Proposition 1.1: Endpoint Estimates for the Uncentered Maximal Operator"
status = "draft"
context = ["ref-an#bg-measure", "ref-an#thm-weak-interp"]
+++

### Proposition 1.1 (Endpoint Bounds for $M$)

For measurable $f, g$ on $\mathbb{R}^d$, define $(M f)(x) := \sup_{B \ni x} |B|^{-1} \int_B |f(y)|\,\mathrm{d}y$ over open Euclidean balls $B \ni x$. Then:
1. Sublinearity ($K = 1$): $0 \le M(f + g)(x) \le M f(x) + M g(x)$ pointwise.
2. Strong $(\infty, \infty)$ bound: $\|M f\|_{L^\infty} \le \|f\|_{L^\infty}$ ($A_\infty = 1$).
3. Weak $(1, 1)$ bound: for every $f \in L^1(\mathbb{R}^d)$ and $\lambda > 0$, $\lambda \cdot |\{x \in \mathbb{R}^d : M f(x) > \lambda\}| \le 3^d \|f\|_{L^1(\mathbb{R}^d)}$ ($A_1 = 3^d$).
