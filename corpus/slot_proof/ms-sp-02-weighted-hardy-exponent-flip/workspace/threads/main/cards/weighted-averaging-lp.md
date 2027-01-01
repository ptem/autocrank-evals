+++
title = "Sharp Weighted $L^p$ Averaging Bound"
kind = "claim"
deps = ["main/power-integral-eval", "main/conjugate-weight-balance"]
+++

## Statement
Let $1 < p < \infty$ and $\alpha > 1/p$. For every measurable function $f : (0, \infty) \to [0, \infty)$, the operator $(T_\alpha f)(x) := x^{-\alpha} \int_0^x t^{\alpha - 1} f(t)\,dt$ satisfies $\|T_\alpha f\|_{L^p(0, \infty)} \le \frac{p}{\alpha p - 1} \|f\|_{L^p(0, \infty)}$.

## Proof
Let $q = p/(p-1)$. Factor the integrand as $t^{\alpha - 1} f(t) = t^{(\alpha - 1)/q - 1/(pq)} \cdot t^{(\alpha - 1)/p + 1/(pq)} f(t)$. By the conjugate-exponent integral inequality, $(T_\alpha f)(x)^p \le x^{-\alpha p} (\int_0^x t^{\alpha - 1 - 1/p}\,dt)^{p/q} \int_0^x t^{\alpha - 1 + 1/q} f(t)^p\,dt = (\alpha - 1/p)^{-(p-1)} x^{-\alpha - 1 + 1/p} \int_0^x t^{\alpha - 1/p} f(t)^p\,dt$. Integrating over $x \in (0, \infty)$ and interchanging the nonnegative integrals gives $\int_0^\infty (T_\alpha f)(x)^p\,dx \le (\alpha - 1/p)^{-(p-1)} \int_0^\infty f(t)^p t^{\alpha - 1/p} (\int_t^\infty x^{-\alpha - 1 + 1/p}\,dx)\,dt = (\alpha - 1/p)^{-p} \int_0^\infty f(t)^p\,dt$. Taking $p$-th roots yields the bound with constant $(\alpha - 1/p)^{-1} = p/(\alpha p - 1)$.
