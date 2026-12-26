+++
title = "Determinant lower bound for entrywise products of PSD matrices"
kind = "claim"
deps = ["entrywise-matrix-product"]
+++

## Statement

For every integer $n \ge 1$ and all positive semidefinite Hermitian matrices $A = (a_{ij}), B = (b_{ij}) \in \mathbb{C}^{n \times n}$, using $A \circ B$ from `entrywise-matrix-product`,
$$\det(A \circ B) \ge \det(A) \prod_{i=1}^n b_{ii}.$$

## Proof
