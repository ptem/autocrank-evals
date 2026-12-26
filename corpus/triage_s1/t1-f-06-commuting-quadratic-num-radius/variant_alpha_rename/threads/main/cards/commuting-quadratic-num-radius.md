+++
title = "Numerical radius product bound for commuting matrices with one quadratic factor"
kind = "claim"
deps = ["matrix-numerical-radius-def"]
+++

## Statement

Let $m \ge 1$ be an integer, and let $P, Q \in \mathbb{C}^{m \times m}$ satisfy $PQ = QP$. Suppose $P$ satisfies $(P - \mu_1 I)(P - \mu_2 I) = 0$ for some scalars $\mu_1, \mu_2 \in \mathbb{C}$. Using $\|\cdot\|$ and $\rho_W(\cdot)$ from `matrix-numerical-radius-def`,
$$\rho_W(PQ) \le \|P\|\, \rho_W(Q).$$

## Proof
