+++
title = "Convolution L^r norm bound on connected semisimple real Lie groups"
kind = "claim"
deps = ["def-lie-measure"]
+++

## Statement

Let $G$ be a connected semisimple real Lie group ($\dim G \ge 1$) equipped with an admissible measure $\mu$ (`def-lie-measure`). For all $1 \le p, q, r \le \infty$ satisfying $\frac{1}{p} + \frac{1}{q} = 1 + \frac{1}{r}$ and all $f \in L^p(G, \mu)$, $g \in L^q(G, \mu)$, the convolution $(f * g)(x) := \int_G f(y) g(y^{-1} x)\,\mathrm{d}\mu(y)$ exists for $\mu$-a.e. $x \in G$ and satisfies $\|f * g\|_{L^r(G, \mu)} \le \|f\|_{L^p(G, \mu)} \|g\|_{L^q(G, \mu)}$.
