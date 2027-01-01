+++
title = "Similarity of rational matrices sharing characteristic and minimal polynomials"
kind = "claim"

[[checks]]
id = "check-char-min-similarity"
kind = "falsification"
path = "checks/check-char-min-similarity.py"
desc = "Verify similarity of matrices with identical charpoly and minpoly for n <= 3 and diagonalizable n = 4, 5"
+++

## Statement

Let $n \ge 1$ be an integer, and let $A, B \in \mathbb{Q}^{n \times n}$ be two rational $n \times n$ matrices having the same characteristic polynomial $\det(x I_n - A) = \det(x I_n - B)$ and the same minimal polynomial over $\mathbb{Q}$. Then $A$ and $B$ are similar over $\mathbb{Q}$ (that is, there exists an invertible matrix $P \in \mathrm{GL}_n(\mathbb{Q})$ such that $B = P^{-1} A P$).

## Proof
