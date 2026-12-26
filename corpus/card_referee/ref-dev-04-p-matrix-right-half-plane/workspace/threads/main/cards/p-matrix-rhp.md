+++
title = "Open right half-plane spectrum for matrices with positive principal minors"
kind = "claim"

[[checks]]
id = "check-p-matrices"
kind = "falsification"
path = "checks/check-p-matrices.py"
description = "Test real matrices with positive principal minors for right-half-plane eigenvalues"
+++

## Statement

Let $n \ge 1$ and let $A \in M_n(\mathbb{R})$ be a matrix all of whose $2^n - 1$ principal minors are strictly positive.
Then every complex eigenvalue $\lambda \in \mathbb{C}$ of $A$ satisfies $\operatorname{Re}(\lambda) > 0$.

## Proof

For any $t \ge 0$, expanding $\det(A + t I_n)$ as a polynomial in $t$ expresses each coefficient of $t^{n-k}$ as the sum of all $k \times k$ principal minors of $A$, which is strictly positive.
Hence $\det(A + t I_n) > 0$ for all $t \ge 0$, showing that $A$ has no real eigenvalue in $(-\infty, 0]$.
Consider the path $A_s = (1 - s) I_n + s A$ for $s \in [0, 1]$. For every $s \in [0, 1]$, every principal minor of $A_s$ is positive, so $A_s$ avoids the nonpositive real axis.
At $s = 0$, all eigenvalues of $A_0 = I_n$ equal $1$, which lies in the open right half-plane.
By continuity of eigenvalues along the path $A_s$ avoiding $0$, every eigenvalue of $A = A_1$ remains in the open right half-plane $\operatorname{Re}(\lambda) > 0$.
