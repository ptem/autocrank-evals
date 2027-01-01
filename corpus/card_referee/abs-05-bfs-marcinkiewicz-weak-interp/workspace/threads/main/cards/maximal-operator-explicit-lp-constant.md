+++
title = "Explicit L^p norm constant for the uncentered maximal operator on R^d"
kind = "claim"
sources = ["ref-an#prop-max-endpoints"]
+++

## Statement

Let $M$ denote the uncentered maximal operator on $\mathbb{R}^d$ (with Lebesgue measure $|\cdot|$) defined in `ref-an#prop-max-endpoints` by
$$(M f)(x) := \sup_{B \ni x} \frac{1}{|B|} \int_B |f(y)|\,\mathrm{d}y,$$
where the supremum runs over all open Euclidean balls $B \subset \mathbb{R}^d$ containing $x$. Then for every $1 < p < \infty$ and every $f \in L^p(\mathbb{R}^d)$,
$$\|M f\|_{L^p(\mathbb{R}^d)} \le 2 \left(\frac{p}{p - 1}\right)^{1/p} 3^{d/p} \|f\|_{L^p(\mathbb{R}^d)}.$$

## Proof

1. By Proposition 1.1 of `ref-an#prop-max-endpoints`, the operator $M$ is sublinear with constant $K = 1$, meaning $|M(f + g)(x)| \le |M f(x)| + |M g(x)|$ for all measurable $f, g$ and all $x \in \mathbb{R}^d$.
2. Moreover, by Proposition 1.1 of `ref-an#prop-max-endpoints`, $M$ satisfies the strong $L^\infty$ bound $\|M f\|_{L^\infty(\mathbb{R}^d)} \le A_\infty \|f\|_{L^\infty(\mathbb{R}^d)}$ with $A_\infty = 1$, and the weak-type $(1, 1)$ inequality
$$\lambda \cdot |\{x \in \mathbb{R}^d : M f(x) > \lambda\}| \le A_1 \|f\|_{L^1(\mathbb{R}^d)} \qquad (\forall \lambda > 0,\; f \in L^1(\mathbb{R}^d))$$
with $A_1 = 3^d$.
3. Fix $1 < p < \infty$. Because $f \in L^p(\mathbb{R}^d)$ decomposes for any threshold $t > 0$ as $f = f \mathbf{1}_{\{|f| > t\}} + f \mathbf{1}_{\{|f| \le t\}} \in L^1(\mathbb{R}^d) + L^\infty(\mathbb{R}^d)$ (since $\int_{|f| > t} |f| \le t^{1-p} \int |f|^p < \infty$), $M$ is well-defined on $L^p(\mathbb{R}^d)$ and satisfies all hypotheses of Theorem 2.1 of `ref-an#thm-weak-interp` with $p_0 = 1 < p < p_1 = \infty$, $K = 1$, $A_0 = 3^d$, and $A_\infty = 1$.
4. Applying the explicit constant formula of Theorem 2.1 of `ref-an#thm-weak-interp` gives
$$\|M f\|_{L^p(\mathbb{R}^d)} \le 2 \left(\frac{p}{p - p_0}\right)^{1/p} A_0^{p_0/p} A_\infty^{1 - p_0/p} \|f\|_{L^p(\mathbb{R}^d)} = 2 \left(\frac{p}{p - 1}\right)^{1/p} 3^{d/p} \|f\|_{L^p(\mathbb{R}^d)}.$$
