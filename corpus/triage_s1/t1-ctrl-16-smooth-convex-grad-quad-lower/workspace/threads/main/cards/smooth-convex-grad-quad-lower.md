+++
title = "Inverse-smoothness gradient-difference lower bound on linearization gap"
kind = "claim"

[[checks]]
id = "check-smooth-convex-lower"
kind = "falsification"
path = "checks/check-smooth-convex-lower.py"
+++

## Statement

Let $d \ge 1$ be an integer, let $L > 0$, and let $f : \mathbb{R}^d \to \mathbb{R}$ be a continuously differentiable convex function whose gradient satisfies $\|\nabla f(x) - \nabla f(y)\|_2 \le L \|x - y\|_2$ for all $x, y \in \mathbb{R}^d$. Then for all $x, y \in \mathbb{R}^d$,
$$f(y) - f(x) - \langle \nabla f(x),\, y - x \rangle \ge \frac{1}{2L} \|\nabla f(y) - \nabla f(x)\|_2^2.$$

## Proof
