+++
title = "Conjugate-Exponent Transform Estimate"
kind = "claim"
deps = []
conventions = ["unitary_ft"]
+++

## Statement
Let $d \ge 1$, $1 \le p \le 2$, and $q \in [2, \infty]$ satisfy $\frac{1}{p} + \frac{1}{q} = 1$.
For every $f \in L^1(\mathbb{R}^d) \cap L^p(\mathbb{R}^d)$, we have $\|\widehat{f}\|_{L^q(\mathbb{R}^d)} \le \|f\|_{L^p(\mathbb{R}^d)}$.

## Proof
Interpolate between the $L^1 \to L^\infty$ bound $\|\widehat{f}\|_\infty \le \|f\|_1$ and the $L^2 \to L^2$ isometry $\|\widehat{f}\|_2 = \|f\|_2$.
