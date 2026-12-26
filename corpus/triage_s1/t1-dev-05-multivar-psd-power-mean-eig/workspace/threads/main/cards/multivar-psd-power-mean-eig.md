+++
title = "Multivariable singular-value power-sum bound for positive semidefinite matrices"
kind = "claim"

[[checks]]
id = "check-multivar-power-sum"
kind = "falsification"
path = "checks/check-multivar-power-sum.py"
+++

## Statement

Let $m \ge 2$ and $n \ge 1$ be integers, let $A_1, \dots, A_m \in \mathbb{R}^{n \times n}$ be symmetric positive semidefinite matrices, and let $p_1, \dots, p_m > 1$ be real exponents satisfying $\sum_{i=1}^m \frac{1}{p_i} = 1$. Ordering singular values $s_1(\cdot) \ge \dots \ge s_n(\cdot)$ and eigenvalues $\lambda_1(\cdot) \ge \dots \ge \lambda_n(\cdot)$ in nonincreasing order, one has
$$s_k(A_1 A_2 \cdots A_m) \le \lambda_k\!\left(\sum_{i=1}^m \frac{1}{p_i} A_i^{p_i}\right) \qquad \text{for every } k \in \{1, \dots, n\}.$$

## Proof
