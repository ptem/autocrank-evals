+++
title = "Diagonal-product upper bound for determinants of positive semidefinite matrices"
kind = "claim"
+++

## Statement

Let $n \ge 1$ and let $A = (a_{ij}) \in M_n(\mathbb{C})$ be a Hermitian positive semidefinite matrix ($v^* A v \ge 0$ for all $v \in \mathbb{C}^n$).
Then $0 \le \det(A) \le \prod_{i=1}^n a_{ii}$.

## Proof

For each $i$, $a_{ii} = e_i^* A e_i \ge 0$ is real and nonnegative, and all eigenvalues of $A$ are nonnegative reals, so $\det(A) \ge 0$.
If $A$ is singular, then $\det(A) = 0 \le \prod_{i=1}^n a_{ii}$ holds directly.
Assume $A$ is nonsingular. Then every eigenvalue of $A$ is strictly positive, so $v^* A v > 0$ for all nonzero $v \in \mathbb{C}^n$; in particular $a_{ii} = e_i^* A e_i > 0$ for every $i = 1, \dots, n$.
Set $D = \operatorname{diag}(a_{11}^{-1/2}, \dots, a_{nn}^{-1/2})$ and $B = D A D$. Since $D^* = D$ is invertible, $B$ is Hermitian positive definite with strictly positive eigenvalues $\mu_1, \dots, \mu_n$.
Each diagonal entry of $B$ equals $b_{ii} = a_{ii}^{-1/2} a_{ii} a_{ii}^{-1/2} = 1$, so $\sum_{i=1}^n \mu_i = \operatorname{tr}(B) = n$.
By the arithmetic-geometric mean inequality on $\mu_1, \dots, \mu_n > 0$, $\det(B)^{1/n} = (\prod_{i=1}^n \mu_i)^{1/n} \le \frac{1}{n}\sum_{i=1}^n \mu_i = 1$, whence $\det(B) \le 1$.
Since $\det(B) = \det(D)^2 \det(A) = (\prod_{i=1}^n a_{ii})^{-1} \det(A)$, we obtain $\det(A) \le \prod_{i=1}^n a_{ii}$.
