+++
title = "Piecewise-Zero Convex Extension of Binomial Polynomials"
kind = "claim"
deps = []
+++

## Statement
The function $f_s(x) := \frac{1}{s!} \prod_{j=0}^{s-1} (x - j)$ for $x \ge s - 1$ and $f_s(x) := 0$ for $0 \le x < s - 1$ is continuous and convex on $[0, \infty)$.

## Proof
On $(s - 1, \infty)$, $f_s''(x) \ge 0$, and at $x = s - 1$ the left derivative $0$ is strictly less than the right derivative $1/s$.
