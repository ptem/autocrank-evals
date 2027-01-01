+++
title = "Symmetric Inverse Kernel for the Shifted Differential Operator"
kind = "claim"
deps = []
+++

## Statement
Let $u_1, u_2 \in C^2([0, 1])$ be the unique solutions of $L_c u = -u'' + q_c(x) u = 0$ satisfying $u_1(0) = 0, u_1'(0) = 1$ and $u_2(1) = 0, u_2'(1) = -1$. Then $W := u_1 u_2' - u_1' u_2$ is a strictly negative constant on $[0, 1]$, and defining the continuous symmetric kernel
\[
G_c(x, y) := -\frac{u_1(\min(x, y))\, u_2(\max(x, y))}{W} \qquad (x, y \in [0, 1]),
\]
the integral operator $(T_{G_c} f)(x) := \int_0^1 G_c(x, y) f(y)\,dy$ maps every $f \in C([0, 1])$ into a function $v = T_{G_c} f \in C^2([0, 1])$ satisfying $L_c v = f$ and $v(0) = v(1) = 0$.

## Proof
Differentiating $W = u_1 u_2' - u_1' u_2$ gives $W' = u_1 u_2'' - u_1'' u_2 = u_1 (q_c u_2) - (q_c u_1) u_2 = 0$, so $W$ is constant. Evaluating at $x = 0$ gives $W = -u_2(0)$. We claim $u_2(x) > 0$ on $[0, 1)$: indeed $u_2(1) = 0$ and $u_2'(1) = -1 < 0$, so $u_2 > 0$ near $1$; if $u_2$ vanished at a largest $x_0 \in [0, 1)$, then integrating $0 = \int_{x_0}^1 u_2 (-u_2'' + q_c u_2)\,dx = \int_{x_0}^1 ((u_2')^2 + q_c u_2^2)\,dx$ (using $u_2(x_0) = u_2(1) = 0$) would force $u_2 \equiv 0$ on $[x_0, 1]$ since $q_c \ge 1$, contradicting $u_2'(1) = -1$. Thus $u_2(0) > 0$ and $W = -u_2(0) < 0$. Clearly $G_c \in C([0, 1]^2)$ satisfies $G_c(x, y) = G_c(y, x)$ and $G_c(0, y) = G_c(1, y) = 0$. For $f \in C([0, 1])$, splitting $v(x) = -W^{-1} u_2(x) \int_0^x u_1(y) f(y)\,dy - W^{-1} u_1(x) \int_x^1 u_2(y) f(y)\,dy$ and differentiating twice shows $v \in C^2([0, 1])$, $v(0) = v(1) = 0$, $v'(x) = -W^{-1}(u_2'(x) \int_0^x u_1 f + u_1'(x) \int_x^1 u_2 f)$ (the boundary terms $-W^{-1} u_2 u_1 f + W^{-1} u_1 u_2 f$ cancel), and $v''(x) = q_c(x) v(x) - W^{-1}(u_2'(x) u_1(x) - u_1'(x) u_2(x)) f(x) = q_c(x) v(x) - f(x)$, so $L_c v = -v'' + q_c v = f$.
