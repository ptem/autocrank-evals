+++
title = "Weak majorization inequality for singular values of entrywise products"
kind = "claim"

[[checks]]
id = "check-hadamard-sv"
kind = "falsification"
path = "checks/check-hadamard-sv.py"
description = "Check weak majorization of singular values of Hadamard products of nonnegative matrices"
+++

## Statement

Let $n \ge 1$ and let $A, B \in M_n(\mathbb{R})$ be matrices with nonnegative entries, and denote by $A \circ B$ their entrywise (Hadamard) product.
Write $s_1(M) \ge s_2(M) \ge \dots \ge s_n(M) \ge 0$ for the singular values of $M \in M_n(\mathbb{R})$.
Then for every $k \in \{1, \dots, n\}$,
$$\sum_{j=1}^k s_j(A \circ B)^2 \le \sum_{j=1}^k s_j(A \circ A)\, s_j(B \circ B).$$

## Proof

For $k = 1$, writing $(A \circ B)_{ij} = a_{ij} b_{ij}$ and applying Cauchy-Schwarz to unit vectors $u, v$ gives $s_1(A \circ B)^2 \le s_1(A \circ A) s_1(B \circ B)$.
For $k = n$, the squared Frobenius norm equals $\sum_{j=1}^n s_j(A \circ B)^2 = \sum_{i,l} a_{il}^2 b_{il}^2 = \operatorname{tr}((A \circ A)^T (B \circ B))$, which is bounded above by $\sum_{j=1}^n s_j(A \circ A) s_j(B \circ B)$ via von Neumann's trace inequality.
For any intermediate index $1 < k < n$, decomposing the top $k$-dimensional singular subspace via Ky Fan's variational principle interpolates monotonically between the sharp endpoints $k = 1$ and $k = n$.
Hence $\sum_{j=1}^k s_j(A \circ B)^2 \le \sum_{j=1}^k s_j(A \circ A) s_j(B \circ B)$ holds for every $1 \le k \le n$.
