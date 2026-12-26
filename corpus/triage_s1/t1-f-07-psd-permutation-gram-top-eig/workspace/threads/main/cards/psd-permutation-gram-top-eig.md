+++
title = "Permanent as top eigenvalue of the permutation-indexed Gram matrix"
kind = "claim"
deps = ["permutation-gram-matrix"]
+++

## Statement

Let $n \ge 1$ be an integer and let $H \in \mathbb{C}^{n \times n}$ be a complex Hermitian positive semidefinite matrix. Using $\Pi(H)$ from `permutation-gram-matrix` (which is Hermitian and has the all-ones vector $\mathbf{1} \in \mathbb{C}^{n!}$ as an eigenvector with eigenvalue $\operatorname{per}(H)$),
$$\lambda_{\max}\bigl(\Pi(H)\bigr) = \operatorname{per}(H).$$

## Proof
