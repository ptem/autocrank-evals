+++
title = "Monotonicity of relative Fisher information under Gaussian convolution"
kind = "claim"
+++

## Statement

Let $d \ge 1$ be an integer, and let $\rho, \nu : \mathbb{R}^d \to (0, \infty)$ be smooth strictly positive probability densities on $\mathbb{R}^d$ with finite relative Fisher information $\mathrm{FI}(\rho \parallel \nu) := \int_{\mathbb{R}^d} \rho(x) \|\nabla \log(\rho(x) / \nu(x))\|_2^2 \, dx < \infty$. For any $t > 0$, let $\rho_t := \rho * \gamma_t$ and $\nu_t := \nu * \gamma_t$ denote their convolutions with the centered isotropic Gaussian density $\gamma_t(z) = (2\pi t)^{-d/2} \exp(-\|z\|_2^2 / (2t))$. Then $\mathrm{FI}(\rho_t \parallel \nu_t) \le \mathrm{FI}(\rho \parallel \nu)$.

## Proof
