+++
title = "Unconditional convergence of direct three-block alternating multipliers for strongly convex quadratics"
kind = "claim"

[[checks]]
id = "check-three-block-splitting"
kind = "falsification"
path = "checks/check-three-block-splitting.py"
+++

## Statement

Consider the separable convex quadratic program
$$\min_{x_1, x_2, x_3} \sum_{i=1}^3 f_i(x_i) \qquad \text{s.t.} \qquad A_1 x_1 + A_2 x_2 + A_3 x_3 = b,$$
where $x_i \in \mathbb{R}^{d_i}$, each $A_i \in \mathbb{R}^{m \times d_i}$ has full column rank, $b \in \operatorname{im}([A_1, A_2, A_3])$ (feasible), and each $f_i(x_i) = \frac{1}{2} x_i^{\top} Q_i x_i + c_i^{\top} x_i$ has symmetric $Q_i = Q_i^{\top} \succeq \mu I_{d_i}$ ($\mu > 0$). For any $\beta > 0$, set $\mathcal{L}_\beta(x_1, x_2, x_3, \lambda) := \sum_{i=1}^3 f_i(x_i) - \langle \lambda,\, \sum_{i=1}^3 A_i x_i - b \rangle + \frac{\beta}{2}\|\sum_{i=1}^3 A_i x_i - b\|_2^2$, and iterate sequentially: minimize $\mathcal{L}_\beta$ over $x_1$, then $x_2$ (using $x_1^{k+1}$), then $x_3$ (using $x_1^{k+1}, x_2^{k+1}$), and set $\lambda^{k+1} := \lambda^k - \beta(\sum_{i=1}^3 A_i x_i^{k+1} - b)$. Then for every $\beta > 0$ and every initialization, the primal iterates $(x_1^k, x_2^k, x_3^k)$ converge to the unique optimal solution.

## Proof
