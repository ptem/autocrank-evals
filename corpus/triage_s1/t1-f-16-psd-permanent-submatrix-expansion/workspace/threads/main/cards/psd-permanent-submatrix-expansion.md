+++
title = "Quadratic principal-minor permanent bound for Hermitian positive semidefinite matrices"
kind = "claim"

[[checks]]
id = "check-psd-perm-expansion"
kind = "falsification"
path = "checks/check-psd-perm-expansion.py"
+++

## Statement

Let $n \ge 2$ be an integer and let $A = (a_{jk}) \in \mathbb{C}^{n \times n}$ be a complex Hermitian positive semidefinite matrix. Let $B$ be the $(n - 1) \times (n - 1)$ principal submatrix obtained by deleting row $1$ and column $1$ of $A$, and for each $k \in \{2, \dots, n\}$ let $B^{(k)}$ be the $(n - 2) \times (n - 2)$ principal submatrix obtained by deleting rows and columns $1$ and $k$ of $A$ (with $\operatorname{per}(\emptyset) := 1$). Then
$$\bigl(a_{11}\operatorname{per}(B)\bigr)^2 + \left(\sum_{k=2}^n |a_{1k}|^2 \operatorname{per}\bigl(B^{(k)}\bigr)\right)^2 \le \bigl(\operatorname{per}(A)\bigr)^2.$$

## Proof
