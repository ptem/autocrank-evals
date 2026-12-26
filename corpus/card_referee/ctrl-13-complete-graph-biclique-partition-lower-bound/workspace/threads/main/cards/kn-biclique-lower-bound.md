+++
title = "Lower bound on complete bipartite edge partitions of K_n"
kind = "claim"
+++

## Statement

Let $n \ge 1$ be an integer, and suppose the edge set of the complete graph $K_n$ on $\{1, \dots, n\}$ is partitioned into the edge sets of $m \ge 0$ complete bipartite subgraphs $H_1, \dots, H_m$, where each $H_k$ has vertex bipartition $(A_k, B_k)$ with disjoint subsets $A_k, B_k \subseteq \{1, \dots, n\}$.
Then $m \ge n - 1$.

## Proof

If $n = 1$, then $m \ge 0 = n - 1$ directly. Assume $n \ge 2$ and suppose for contradiction that $m \le n - 2$.
Consider the homogeneous system of $m + 1$ linear equations in $n$ real unknowns $x_1, \dots, x_n$: $\sum_{i=1}^n x_i = 0$ and $\sum_{u \in A_k} x_u = 0$ for $k = 1, \dots, m$.
Because $m + 1 \le n - 1 < n$, this system has a nonzero real solution $(x_1, \dots, x_n) \in \mathbb{R}^n \setminus \{\mathbf{0}\}$.
For each $k$, since $A_k \cap B_k = \emptyset$, expanding $(\sum_{u \in A_k} x_u)(\sum_{v \in B_k} x_v)$ equals the sum of $x_u x_v$ over all edges $\{u, v\}$ of $H_k$.
Because $H_1, \dots, H_m$ partition the edges of $K_n$, we obtain $\sum_{1 \le i < j \le n} x_i x_j = \sum_{k=1}^m (\sum_{u \in A_k} x_u)(\sum_{v \in B_k} x_v) = 0$.
Combining this with $\sum_{i=1}^n x_i = 0$ gives $\sum_{i=1}^n x_i^2 = (\sum_{i=1}^n x_i)^2 - 2 \sum_{1 \le i < j \le n} x_i x_j = 0$.
Since $x_1, \dots, x_n \in \mathbb{R}$, this forces $x_1 = \dots = x_n = 0$, contradicting $(x_1, \dots, x_n) \neq \mathbf{0}$. Hence $m \ge n - 1$.
