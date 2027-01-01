+++
title = "Neumann-series local analyticity of the resolvent"
kind = "claim"
deps = ["def-semigroup-bounds"]
+++

## Statement

The resolvent $z \mapsto R(z, L)$ is holomorphic on the open resolvent set $\rho(L)$. Specifically, for every $z_0 \in \rho(L)$ and every $z \in \mathbb{C}$ with $|z - z_0| < \|R(z_0, L)\|^{-1}$, we have $z \in \rho(L)$ with $R(z, L) = \sum_{k=0}^\infty (z_0 - z)^k R(z_0, L)^{k+1}$ and $\|R(z, L)\| \le \|R(z_0, L)\| / (1 - |z - z_0| \|R(z_0, L)\|)$; in particular, $z \mapsto R(z, L)$ is holomorphic on $\{\operatorname{Re}z > s(L)\}$.
