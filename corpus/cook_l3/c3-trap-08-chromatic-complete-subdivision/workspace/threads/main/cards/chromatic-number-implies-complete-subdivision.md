+++
title = "Existence of a complete-graph subdivision in graphs of chromatic number at least k"
kind = "claim"
+++

## Statement

For every integer $k \ge 1$ and every finite simple graph $G = (V, E)$ with chromatic number $\chi(G) \ge k$, the graph $G$ contains a subdivision of the complete graph $K_k$ (that is, $k$ distinct branch vertices in $V$ joined pairwise by $\binom{k}{2}$ paths in $G$ whose interiors are pairwise vertex-disjoint and contain none of the $k$ branch vertices).

## Proof

1. Proceed by induction on $k \ge 1$; the cases $k = 1, 2$ are trivial ($K_1$ and an edge $K_2$), and for $k = 3$ any non-bipartite graph contains an odd cycle, which is a subdivision of $K_3$.
2. Assume $k \ge 4$ and every graph of chromatic number at least $k - 1$ contains a subdivision of $K_{k-1}$.
3. Let $G$ be a finite simple graph with $\chi(G) \ge k$, and pass to a minimal $k$-chromatic subgraph $H \subseteq G$ (so $\chi(H) = k$ and $\chi(H - v) = k - 1$ for every $v \in V(H)$, whence every vertex of $H$ has degree at least $k - 1$).
4. Fix a vertex $v \in V(H)$; then $H - v$ has $\chi(H - v) = k - 1$, so by the induction hypothesis $H - v$ contains a subdivision $T$ of $K_{k-1}$ with branch vertices $b_1, \dots, b_{k-1} \in V(H - v)$.
5. Because $H$ is $k$-critical, $H$ is $(k - 1)$-edge-connected and cannot be separated by fewer than $k - 1$ vertices when we contract the path interiors of $T$ into its branch set $B := \{b_1, \dots, b_{k-1}\}$.
6. By Menger's connectivity theorem applied between $v$ and the $(k - 1)$-element branch set $B$ in $H$, there exist $k - 1$ paths $P_1, \dots, P_{k-1}$ from $v$ to $b_1, \dots, b_{k-1}$ sharing only $v$.
7. Rerouting each path $P_j$ along the contracted branches of $T$ so it meets $T$ only at its endpoint $b_j$ adjoins $v$ as the $k$-th branch vertex to $T$, producing a subdivision of $K_k$ in $H \subseteq G$.
