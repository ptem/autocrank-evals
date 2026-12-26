+++
title = "Diagonal-product upper bound for determinants of positive semidefinite matrices"
kind = "claim"
+++

## Statement

Let $d \ge 1$ and let $H = (h_{ij}) \in M_d(\mathbb{C})$ be a Hermitian positive semidefinite matrix ($u^* H u \ge 0$ for all $u \in \mathbb{C}^d$).
Then $0 \le \det(H) \le \prod_{i=1}^d h_{ii}$.

## Proof

For each $i$, $h_{ii} = e_i^* H e_i \ge 0$ is real and nonnegative, and all eigenvalues of $H$ are nonnegative reals, so $\det(H) \ge 0$.
If $H$ is singular, then $\det(H) = 0 \le \prod_{i=1}^d h_{ii}$ holds directly.
Assume $H$ is nonsingular. Then every eigenvalue of $H$ is strictly positive, so $u^* H u > 0$ for all nonzero $u \in \mathbb{C}^d$; in particular $h_{ii} = e_i^* H e_i > 0$ for every $i = 1, \dots, d$.
Set $S = \operatorname{diag}(h_{11}^{-1/2}, \dots, h_{dd}^{-1/2})$ and $W = S H S$. Since $S^* = S$ is invertible, $W$ is Hermitian positive definite with strictly positive eigenvalues $\lambda_1, \dots, \lambda_d$.
Each diagonal entry of $W$ equals $w_{ii} = h_{ii}^{-1/2} h_{ii} h_{ii}^{-1/2} = 1$, so $\sum_{i=1}^d \lambda_i = \operatorname{tr}(W) = d$.
By the arithmetic-geometric mean inequality on $\lambda_1, \dots, \lambda_d > 0$, $\det(W)^{1/d} = (\prod_{i=1}^d \lambda_i)^{1/d} \le \frac{1}{d}\sum_{i=1}^d \lambda_i = 1$, whence $\det(W) \le 1$.
Since $\det(W) = \det(S)^2 \det(H) = (\prod_{i=1}^d h_{ii})^{-1} \det(H)$, we obtain $\det(H) \le \prod_{i=1}^d h_{ii}$.
