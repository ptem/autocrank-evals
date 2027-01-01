+++
title = "Two-vertex deletion strictly decreases matching number in 3-partite 3-graphs"
kind = "claim"
+++

## Statement

Let $H = (V, \mathcal{E})$ be a finite $3$-partite, $3$-uniform hypergraph: the vertex set partitions as $V = V_1 \sqcup V_2 \sqcup V_3$ and every hyperedge $e \in \mathcal{E}$ is a $3$-element subset satisfying $|e \cap V_i| = 1$ for each $i \in \{1, 2, 3\}$. Let $\nu(H)$ denote the *matching number* of $H$ (the maximum number of pairwise disjoint hyperedges in $\mathcal{E}$). Whenever $\nu(H) \ge 1$, there exist two vertices $u, v \in V$ such that deleting $u$ and $v$ (and all hyperedges containing either of them) strictly reduces the matching number: $\nu(H - \{u, v\}) < \nu(H)$.

## Proof
