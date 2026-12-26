+++
title = "Numerical radius product bound for commuting matrices with one quadratic factor"
kind = "claim"
deps = ["matrix-numerical-radius-def"]
+++

## Statement

Let $n \ge 1$ be an integer, and let $A, B \in \mathbb{C}^{n \times n}$ satisfy $AB = BA$. Suppose $A$ is quadratic, meaning there exist scalars $\alpha, \beta \in \mathbb{C}$ such that $(A - \alpha I)(A - \beta I) = 0$. Using $\| \cdot \|$ and $w(\cdot)$ from `matrix-numerical-radius-def`,
$$w(AB) \le \|A\|\, w(B).$$

## Proof
