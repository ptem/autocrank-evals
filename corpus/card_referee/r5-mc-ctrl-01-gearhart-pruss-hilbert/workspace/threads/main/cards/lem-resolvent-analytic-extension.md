+++
title = "Neumann-series local analyticity of the resolvent"
kind = "claim"
deps = ["def-semigroup-bounds"]
+++

## Statement

The resolvent $\lambda \mapsto R(\lambda, A)$ is holomorphic on the open resolvent set $\rho(A)$. Specifically, for every $\lambda_0 \in \rho(A)$ and every $\lambda \in \mathbb{C}$ with $|\lambda - \lambda_0| < \|R(\lambda_0, A)\|^{-1}$, we have $\lambda \in \rho(A)$ with $R(\lambda, A) = \sum_{k=0}^\infty (\lambda_0 - \lambda)^k R(\lambda_0, A)^{k+1}$ and $\|R(\lambda, A)\| \le \|R(\lambda_0, A)\| / (1 - |\lambda - \lambda_0| \|R(\lambda_0, A)\|)$; in particular, $\lambda \mapsto R(\lambda, A)$ is holomorphic on $\{\operatorname{Re}\lambda > s(A)\}$.
