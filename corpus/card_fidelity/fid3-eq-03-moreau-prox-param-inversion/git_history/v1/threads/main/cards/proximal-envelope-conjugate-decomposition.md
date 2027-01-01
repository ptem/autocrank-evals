+++
title = "Conjugate decomposition identities for quadratic infimal convolution and proximal maps"
kind = "claim"
deps = ["def-prox-envelope"]
+++

## Statement

For every real Hilbert space $H$, every proper lower semicontinuous convex function $f : H \to (-\infty, +\infty]$ with convex conjugate $f^*(z) := \sup_{y \in H} (\langle z, y \rangle - f(y))$, every $x \in H$, and every $\lambda > 0$ (using `def-prox-envelope`),
$$x = P_\lambda f(x) + \lambda \, P_{\lambda^{-1}} f^*(\lambda^{-1} x) \quad \text{and} \quad e_\lambda f(x) + e_{\lambda^{-1}} f^*(\lambda^{-1} x) = \frac{1}{2\lambda} \|x\|^2.$$
