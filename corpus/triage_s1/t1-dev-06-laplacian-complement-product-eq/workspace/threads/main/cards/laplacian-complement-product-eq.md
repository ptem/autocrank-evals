+++
title = "Universal-vertex characterization of equality in Laplacian complement eigenvalue products"
kind = "claim"

[[checks]]
id = "check-laplacian-prod-eq"
kind = "falsification"
path = "checks/check-laplacian-prod-eq.py"
+++

## Statement

For a finite simple graph $G$ on $n \ge 4$ vertices with complement $\overline{G}$, let $\mu_1(H) \ge \mu_2(H) \ge \dots \ge \mu_n(H) = 0$ denote the eigenvalues of the Laplacian matrix $L(H) = D(H) - A(H)$. Suppose $k$ is an integer satisfying $1 \le k \le \frac{3n}{4}$ and
$$\mu_k(G)\,\mu_k(\overline{G}) = n(n - k).$$
Then at least one of $G$ or $\overline{G}$ contains a universal vertex (a vertex of degree $n - 1$).

## Proof
