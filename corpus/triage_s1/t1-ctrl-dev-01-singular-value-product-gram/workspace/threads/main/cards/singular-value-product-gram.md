+++
title = "Gram-sum singular-value upper bound for matrix adjoint products"
kind = "claim"

[[checks]]
id = "check-sv-product-gram"
kind = "falsification"
path = "checks/check-sv-product-gram.py"
+++

## Statement

For every integer $n \ge 1$ and all matrices $A, B \in \mathbb{C}^{n \times n}$, let $s_1(M) \ge s_2(M) \ge \dots \ge s_n(M) \ge 0$ denote the singular values of $M \in \mathbb{C}^{n \times n}$ arranged in nonincreasing order (counting multiplicity). Then for every $j \in \{1, \dots, n\}$,
$$2\, s_j(A B^*) \le s_j(A^* A + B^* B).$$

## Proof
