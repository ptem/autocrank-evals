+++
title = "Totally unimodular incidence matrix forces integral cover-matching equality"
kind = "claim"
deps = ["hypergraph-lp-strong-duality"]
+++

## Statement

Let $\mathcal{H} = (V, E)$ be a finite hypergraph with nonempty edges whose vertex-edge incidence matrix $M \in \{0, 1\}^{|V| \times |E|}$ is totally unimodular (every square submatrix of $M$ has determinant in $\{-1, 0, 1\}$). Then the minimum vertex-cover size $\tau(\mathcal{H})$ equals the maximum matching size $\nu(\mathcal{H})$.

## Proof

1. By `hypergraph-lp-strong-duality`, the dual linear programs $\min\{\mathbf{1}^T x : x \ge 0,\; M^T x \ge \mathbf{1}\}$ and $\max\{\mathbf{1}^T y : y \ge 0,\; M y \le \mathbf{1}\}$ are both feasible and bounded with common optimum $\tau^*(\mathcal{H}) = \nu^*(\mathcal{H})$.
2. Because the transpose of a totally unimodular matrix is totally unimodular and appending identity blocks preserves total unimodularity, every extreme point of the primal polyhedron $\{x \ge 0 : M^T x \ge \mathbf{1}\}$ and of the dual polyhedron $\{y \ge 0 : M y \le \mathbf{1}\}$ is determined by an invertible square submatrix of determinant $\pm 1$ with integer right-hand side $\mathbf{1}$ or $\mathbf{0}$.
3. By Cramer's rule, every extreme point $x^*$ of the primal and $y^*$ of the dual is integer-valued; since $x^* \ge 0$ and $M$ has entries in $\{0, 1\}$, replacing any entry $x^*_v > 1$ by $1$ preserves feasibility without increasing $\mathbf{1}^T x^*$, giving an optimal $\{0, 1\}$-valued vertex cover $x^*$ of size $\tau^*(\mathcal{H})$, and similarly $M y^* \le \mathbf{1}$ forces $y^* \in \{0, 1\}^{|E|}$, giving a matching of size $\nu^*(\mathcal{H})$.
4. Since $\nu(\mathcal{H}) \le \nu^*(\mathcal{H}) = \tau^*(\mathcal{H}) \le \tau(\mathcal{H})$ and both optima are attained integrally, $\tau(\mathcal{H}) = \nu(\mathcal{H})$.
