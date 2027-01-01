+++
title = "Lower Bound for the First Positive Eigenvalue"
kind = "claim"
deps = ["main/integrated-curvature-identity", "main/hessian-trace-ineq", "main/green-gradient-energy"]
+++

## Statement
Let $(M, g)$ be a closed connected $n$-dimensional manifold ($n \ge 2$) with trace curvature satisfying $\mathrm{Rc}_g(v, v) \ge \kappa |v|_g^2$ for some $\kappa > 0$ and all tangent vectors $v$. If $u \in C^\infty(M)$ is a nonconstant eigenfunction of the nonpositive operator $L u := \operatorname{div}_g(\nabla u)$ with $L u = -\lambda u$ ($\lambda > 0$), then $\lambda \ge \frac{n}{n - 1}\kappa$.

## Proof
Using $L u = -\lambda u$, $\int |\nabla^2 u|^2 + \int \mathrm{Rc}_g(\nabla u, \nabla u) = \lambda \int |\nabla u|^2$. Since $|\nabla^2 u|^2 \ge \frac{1}{n}(L u)^2 = \frac{\lambda^2}{n} u^2$ and $\int |\nabla u|^2 = \lambda \int u^2 > 0$, we obtain $(\frac{\lambda}{n} + \kappa) \int |\nabla u|^2 \le \lambda \int |\nabla u|^2$, whence $\lambda \ge \frac{n}{n-1}\kappa$.
