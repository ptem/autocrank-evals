+++
title = "Global convergence of quadratic-optimal momentum on smooth strongly convex objectives"
kind = "claim"

[[checks]]
id = "check-momentum-convergence"
kind = "falsification"
path = "checks/check-momentum-convergence.py"
+++

## Statement

Let $d \ge 1$ be an integer, let $0 < \mu < L$, and let $f \in C^1(\mathbb{R}^d)$ be $\mu$-strongly convex and $L$-smooth, meaning $\mu \|x - y\|_2^2 \le \langle \nabla f(x) - \nabla f(y),\, x - y \rangle$ and $\|\nabla f(x) - \nabla f(y)\|_2 \le L \|x - y\|_2$ for all $x, y \in \mathbb{R}^d$, with unique global minimizer $x^* \in \mathbb{R}^d$. Set the quadratic-optimal step and momentum parameters
$$\alpha := \frac{4}{(\sqrt{L} + \sqrt{\mu})^2}, \qquad \beta := \left(\frac{\sqrt{L} - \sqrt{\mu}}{\sqrt{L} + \sqrt{\mu}}\right)^2.$$
Then for every initial pair $(x_{-1}, x_0) \in \mathbb{R}^d \times \mathbb{R}^d$, the recursion $x_{k+1} := x_k - \alpha \nabla f(x_k) + \beta (x_k - x_{k-1})$ ($k \ge 0$) satisfies $\lim_{k \to \infty} x_k = x^*$.

## Proof
