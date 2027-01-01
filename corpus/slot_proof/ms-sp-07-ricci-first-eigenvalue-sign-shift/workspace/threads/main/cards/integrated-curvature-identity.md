+++
title = "Integrated Second-Derivative Curvature Identity"
kind = "claim"
deps = []
+++

## Statement
For every smooth function $u \in C^\infty(M)$ on a closed connected $n$-dimensional manifold $(M, g)$ equipped with the nonnegative operator $\Delta_g u := -\operatorname{div}_g(\nabla u)$, we have $\int_M \bigl(|\nabla^2 u|^2 - \langle \nabla u, \nabla(\Delta_g u) \rangle + \mathrm{Rc}_g(\nabla u, \nabla u)\bigr)\,dV_g = 0$.

## Proof
Integrate the pointwise identity $\frac{1}{2}\operatorname{div}_g(\nabla |\nabla u|^2) = |\nabla^2 u|^2 + \langle \nabla u, \nabla(\operatorname{div}_g \nabla u) \rangle + \mathrm{Rc}_g(\nabla u, \nabla u)$ over the closed manifold $M$ using the divergence theorem and $\operatorname{div}_g \nabla u = -\Delta_g u$.
