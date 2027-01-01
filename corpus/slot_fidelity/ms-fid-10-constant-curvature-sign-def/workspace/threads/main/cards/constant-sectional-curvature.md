+++
title = "Algebraic Form of Constant Sectional Curvature"
kind = "claim"
deps = ["main/def-curvature-endomorphism"]
+++

## Statement
Let $(M, g)$ be a smooth manifold of dimension $n \ge 2$ with positive-definite metric tensor $g$, and let $c \in \mathbb{R}$.
Then $(M, g)$ has constant sectional curvature $c$ if and only if
$R(X, Y)Z = c\bigl(g(Y, Z)X - g(X, Z)Y\bigr)$ for all smooth vector fields $X, Y, Z$ on $M$.

## Proof
Define the algebraic curvature tensor $R_0(X,Y)Z := c(g(Y,Z)X - g(X,Z)Y)$. Both $R$ and $R_0$ satisfy the curvature symmetries, and for orthonormal $X, Y$ one computes $g(R_0(X,Y)Y, X) = c(g(Y,Y)g(X,X) - g(X,Y)^2) = c$; polarization of curvature tensors then forces $R = R_0$ iff $K \equiv c$.
