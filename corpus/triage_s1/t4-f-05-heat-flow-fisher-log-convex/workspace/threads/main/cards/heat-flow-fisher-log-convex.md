+++
title = "Log-convexity of Fisher information along the multidimensional heat flow"
kind = "claim"
+++

## Statement

Let $d \ge 1$ be an integer, let $\Lambda \subset \mathbb{R}^d$ be a full-rank lattice, and let $\mathbb{T}^d_\Lambda := \mathbb{R}^d / \Lambda$ be the corresponding flat $d$-dimensional torus equipped with its Lebesgue measure $dx$. For any smooth strictly positive probability density $f_0 : \mathbb{T}^d_\Lambda \to (0, \infty)$ ($\int_{\mathbb{T}^d_\Lambda} f_0(x)\,dx = 1$), let $(f_t)_{t \ge 0}$ solve the heat equation $\partial_t f_t = \frac{1}{2} \Delta f_t$, and define its Fisher information $I(t) := \int_{\mathbb{T}^d_\Lambda} \frac{\|\nabla f_t(x)\|_2^2}{f_t(x)} \, dx$. Then whenever $f_0$ is nonconstant, $t \mapsto \log I(t)$ is convex on $[0, \infty)$; in particular, $I\!\left(\frac{t_1 + t_2}{2}\right) \le \sqrt{I(t_1)\, I(t_2)}$ for all $0 \le t_1 < t_2$.

## Proof
