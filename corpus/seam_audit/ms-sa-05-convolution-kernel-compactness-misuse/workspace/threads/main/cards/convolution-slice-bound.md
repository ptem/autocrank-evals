+++
title = "Boundedness and Slice Integrability of Symmetric Convolutions"
kind = "claim"
deps = []
+++

## Statement
Let $k \in C^\infty(\mathbb{R}) \cap L^1(\mathbb{R}) \cap L^2(\mathbb{R})$ be a real-valued, even, nonzero function (for instance $k(z) = e^{-z^2/2}$). Define the integral operator $(T_k f)(x) := \int_{\mathbb{R}} k(x - y) f(y)\,dy$ with kernel $K(x, y) := k(x - y)$. Then $T_k$ is a bounded self-adjoint operator on $L^2(\mathbb{R})$ with $\|T_k\| \le \|k\|_{L^1(\mathbb{R})}$, and its kernel satisfies the uniform slice square-integrability bound $\sup_{x \in \mathbb{R}} \int_{\mathbb{R}} |K(x, y)|^2\,dy = \|k\|_{L^2(\mathbb{R})}^2 < \infty$.

## Proof
Since $k$ is real and even, $K(x, y) = k(x - y) = k(y - x) = \overline{K(y, x)}$, and translation invariance of Lebesgue measure gives $\int_{\mathbb{R}} |K(x, y)|\,dy = \|k\|_{L^1(\mathbb{R})}$ for every $x \in \mathbb{R}$ and $\int_{\mathbb{R}} |K(x, y)|\,dx = \|k\|_{L^1(\mathbb{R})}$ for every $y \in \mathbb{R}$. By the Section~1 symmetric-slice boundedness criterion, $T_k$ is a bounded self-adjoint operator on $L^2(\mathbb{R})$ with $\|T_k\| \le \|k\|_{L^1(\mathbb{R})}$. Similarly, translation invariance gives $\int_{\mathbb{R}} |K(x, y)|^2\,dy = \int_{\mathbb{R}} |k(z)|^2\,dz = \|k\|_{L^2(\mathbb{R})}^2 < \infty$ uniformly for all $x \in \mathbb{R}$.
