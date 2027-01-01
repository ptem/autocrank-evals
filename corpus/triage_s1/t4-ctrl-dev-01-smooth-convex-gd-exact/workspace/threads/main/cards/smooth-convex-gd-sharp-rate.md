+++
title = "Exact worst-case suboptimality rate for unit-step gradient descent"
kind = "claim"

[[checks]]
id = "check-gd-exact-rate"
kind = "falsification"
path = "checks/check-gd-exact-rate.py"
+++

## Statement

Let $d \ge 1$ and $N \ge 1$ be integers, let $L > 0$, and let $f : \mathbb{R}^d \to \mathbb{R}$ be a differentiable convex function whose gradient is $L$-Lipschitz continuous ($\|\nabla f(x) - \nabla f(y)\|_2 \le L \|x - y\|_2$ for all $x, y \in \mathbb{R}^d$) and which attains a global minimum at some point $x^* \in \mathbb{R}^d$. For any initial point $x_0 \in \mathbb{R}^d$, define the gradient iterates $x_{k+1} := x_k - \frac{1}{L} \nabla f(x_k)$ for $k = 0, 1, \dots, N - 1$. Then
$$f(x_N) - f(x^*) \le \frac{L}{4N + 2} \|x_0 - x^*\|_2^2.$$

## Proof
