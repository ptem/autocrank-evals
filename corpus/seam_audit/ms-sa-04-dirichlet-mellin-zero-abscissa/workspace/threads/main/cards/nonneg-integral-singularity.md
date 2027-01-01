+++
title = "Real-Axis Singularity of Nonnegative Integral Transforms"
kind = "claim"
deps = []
+++

## Statement
Let $A : [1, \infty) \to [0, \infty)$ be locally integrable and nonnegative, and suppose the integral transform $I(s) := \int_1^\infty A(x) x^{-s - 1}\,dx$ has finite abscissa of convergence $\sigma_0 \in \mathbb{R}$ (so the integral converges for $\operatorname{Re}(s) > \sigma_0$ and diverges for $\operatorname{Re}(s) < \sigma_0$). Then $I(s)$ cannot be analytically continued to any open neighborhood of $s = \sigma_0$.

## Proof
Suppose for contradiction that $I(s)$ extends holomorphically to an open disk around $\sigma_0$. Fix $\sigma_1 = \sigma_0 + 1$; then the power series of $I(s)$ centered at $\sigma_1$ converges at some real point $\sigma_2 < \sigma_0$, with radius $R > \sigma_1 - \sigma_2$. For $\operatorname{Re}(s) > \sigma_0$, differentiating under the integral sign gives $I^{(k)}(\sigma_1) = (-1)^k \int_1^\infty A(x) (\log x)^k x^{-\sigma_1 - 1}\,dx$, so at $s = \sigma_2$ the Taylor series has all nonnegative terms:
\[
I(\sigma_2) = \sum_{k=0}^\infty \frac{(\sigma_1 - \sigma_2)^k}{k!} \int_1^\infty A(x) (\log x)^k x^{-\sigma_1 - 1}\,dx.
\]
By monotone convergence for nonnegative integrands, we may interchange sum and integral to obtain $\int_1^\infty A(x) x^{-\sigma_2 - 1}\,dx = I(\sigma_2) < \infty$, contradicting that $\sigma_0 > \sigma_2$ is the abscissa of convergence of $I(s)$.
