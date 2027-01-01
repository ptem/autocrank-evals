+++
title = "Similarity of rational matrices sharing characteristic and minimal polynomials"
kind = "claim"

[[checks]]
id = "check-char-min-similarity"
kind = "falsification"
path = "checks/check-char-min-similarity.py"
desc = "Verify similarity of matrices with identical charpoly and minpoly for d <= 3 and diagonalizable d = 4, 5"
+++

## Statement

Let $d \ge 1$ be an integer, and let $M, N \in \mathbb{Q}^{d \times d}$ be two rational $d \times d$ matrices having the same characteristic polynomial $\det(\lambda I_d - M) = \det(\lambda I_d - N)$ and the same minimal polynomial over $\mathbb{Q}$. Then $M$ and $N$ are similar over $\mathbb{Q}$ (that is, there exists an invertible matrix $S \in \mathrm{GL}_d(\mathbb{Q})$ such that $N = S^{-1} M S$).

## Proof
