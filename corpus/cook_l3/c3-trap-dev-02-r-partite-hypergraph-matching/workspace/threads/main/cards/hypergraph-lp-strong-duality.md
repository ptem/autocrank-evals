+++
title = "Fractional vertex cover equals fractional matching in finite hypergraphs"
kind = "claim"
+++

## Statement

Let $\mathcal{H} = (V, E)$ be a finite hypergraph with vertex-edge incidence matrix $M \in \{0, 1\}^{|V| \times |E|}$ ($M_{v, e} = 1$ iff $v \in e$) and every edge nonempty. Define the fractional vertex-cover number $\tau^*(\mathcal{H}) := \min\{\mathbf{1}^T x : x \in \mathbb{R}_{\ge 0}^{|V|},\; M^T x \ge \mathbf{1}\}$ and the fractional matching number $\nu^*(\mathcal{H}) := \max\{\mathbf{1}^T y : y \in \mathbb{R}_{\ge 0}^{|E|},\; M y \le \mathbf{1}\}$. Then $\tau^*(\mathcal{H}) = \nu^*(\mathcal{H})$, and both optima are attained.

## Proof

1. Because every edge $e \in E$ is nonempty, the all-ones vector $x = \mathbf{1} \in \mathbb{R}_{\ge 0}^{|V|}$ satisfies $(M^T \mathbf{1})_e = |e| \ge 1$, so the primal minimization linear program defining $\tau^*(\mathcal{H})$ is feasible.
2. Likewise the zero vector $y = \mathbf{0} \in \mathbb{R}_{\ge 0}^{|E|}$ satisfies $M \mathbf{0} = \mathbf{0} \le \mathbf{1}$, so the dual maximization linear program defining $\nu^*(\mathcal{H})$ is feasible.
3. For any feasible $x, y$, weak duality gives $\mathbf{1}^T y \le (M^T x)^T y = x^T (M y) \le x^T \mathbf{1} = \mathbf{1}^T x$, so both programs have finite optimal values.
4. By linear programming strong duality for feasible bounded linear programs, both optima are attained and satisfy $\tau^*(\mathcal{H}) = \nu^*(\mathcal{H})$.
