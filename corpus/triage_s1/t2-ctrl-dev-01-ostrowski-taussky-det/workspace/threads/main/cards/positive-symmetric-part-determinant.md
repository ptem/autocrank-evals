+++
title = "Determinant lower bound from a positive definite symmetric part"
kind = "claim"

[[checks]]
id = "check-symmetric-part-det"
kind = "falsification"
path = "checks/check-symmetric-part-det.py"
desc = "Adversarial exact and high-norm skew-perturbation check of det(A) >= det((A+A^T)/2) > 0"
+++

## Statement

Let $n \ge 1$ be an integer, and let $A \in \mathbb{R}^{n \times n}$ be a real square matrix whose symmetric part $H := \frac{1}{2}(A + A^{\top})$ is positive definite (meaning $x^{\top} H x > 0$ for every nonzero $x \in \mathbb{R}^n$). Then $\det(A) \ge \det(H) > 0$, with equality if and only if $A$ is symmetric ($A = A^{\top}$).

## Proof
