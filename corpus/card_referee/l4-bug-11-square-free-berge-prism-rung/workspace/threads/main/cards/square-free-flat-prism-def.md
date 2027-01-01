+++
title = "Square-free graphs, odd holes, prisms, rungs, and even pairs"
kind = "definition"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph.
- A **hole** in $G$ is an induced cycle of length at least $4$, and an **antihole** is the complement of a hole. A graph is **odd-hole-free** if it contains no odd hole and no odd antihole as an induced subgraph.
- A graph is **square-free** if it contains no induced $4$-cycle $C_4$.
- A **prism** in $G$ is an induced subgraph consisting of two vertex-disjoint triangles $\{a_1, a_2, a_3\}$ and $\{b_1, b_2, b_3\}$ joined by three pairwise vertex-disjoint induced paths $P_1, P_2, P_3$ (called the **rungs** of the prism) where each $P_i$ has endpoints $a_i$ and $b_i$ ($i = 1, 2, 3$), and there are no edges between distinct rungs $P_i, P_j$ other than the six triangle edges $a_i a_j$ and $b_i b_j$. The **length** of a rung $P_i$ is its number of edges ($\ge 1$); note that a rung of length $1$ is a single edge $a_i b_i$.
- A prism is **long** if every rung has length at least $2$, and **short-rung** if at least one rung has length $1$.
- A pair of non-adjacent vertices $\{u, v\} \subset V$ is an **even pair** in $G$ if every induced path in $G$ with endpoints $u$ and $v$ has even length (an even number of edges).
