+++
title = "Two-sided eigenvalue sandwich inequality for sums of Hermitian matrices"
kind = "claim"
sources = ["ref_la#hermitian-spectral-basis"]

[[checks]]
id = "check-hermitian-bounds"
kind = "sanity"
path = "checks/check-hermitian-bounds.py"
description = "Check two-sided Hermitian eigenvalue bounds on random complex non-commuting, singular, and repeated-eigenvalue matrices"
+++

## Statement

Let $n \ge 1$ and let $A, B \in M_n(\mathbb{C})$ be Hermitian matrices. For any Hermitian $M \in M_n(\mathbb{C})$, list its real eigenvalues in nonincreasing order (counting multiplicity) as $\lambda_1(M) \ge \dots \ge \lambda_n(M)$.
Then for every $k \in \{1, \dots, n\}$, $\lambda_k(A) + \lambda_n(B) \le \lambda_k(A + B) \le \lambda_k(A) + \lambda_1(B)$.

## Proof

Using the Hermitian spectral theorem (`ref_la#hermitian-spectral-basis`), pick orthonormal eigenbases $u_1, \dots, u_n$ for $A$, $z_1, \dots, z_n$ for $B$, and $w_1, \dots, w_n$ for $A + B$ matching their nonincreasing eigenvalue orderings.
Fix $k \in \{1, \dots, n\}$ and define $U = \operatorname{span}\{u_k, \dots, u_n\}$ and $W = \operatorname{span}\{w_1, \dots, w_k\}$ in $\mathbb{C}^n$.
Because $\dim U + \dim W = (n - k + 1) + k = n + 1 > n$, the intersection $U \cap W$ contains a unit vector $v$ ($\|v\|_2 = 1$).
Expanding $v = \sum_{j=k}^n \alpha_j u_j$ with $\sum_{j=k}^n |\alpha_j|^2 = 1$ gives $\langle A v, v \rangle = \sum_{j=k}^n \lambda_j(A)|\alpha_j|^2 \le \lambda_k(A)$.
Expanding $v = \sum_{j=1}^k \beta_j w_j$ with $\sum_{j=1}^k |\beta_j|^2 = 1$ gives $\langle (A + B) v, v \rangle = \sum_{j=1}^k \lambda_j(A + B)|\beta_j|^2 \ge \lambda_k(A + B)$.
Similarly, expanding $v$ in $z_1, \dots, z_n$ gives $\langle B v, v \rangle \le \lambda_1(B)$. Combining these yields $\lambda_k(A + B) \le \langle (A + B)v, v \rangle = \langle A v, v \rangle + \langle B v, v \rangle \le \lambda_k(A) + \lambda_1(B)$.
For the lower bound, $-B$ is Hermitian with eigenvalues $-\lambda_n(B) \ge \dots \ge -\lambda_1(B)$, so $\lambda_1(-B) = -\lambda_n(B)$. Applying the upper bound to $(A + B)$ and $-B$ yields $\lambda_k(A) \le \lambda_k(A + B) - \lambda_n(B)$, i.e., $\lambda_k(A) + \lambda_n(B) \le \lambda_k(A + B)$.
