+++
title = "Edge-identifying vertex cover number"
kind = "definition"
+++

## Statement

Let $G = (V, E)$ be a finite simple undirected graph with $n = |V|$ vertices, $m = |E| \ge 1$ edges, and maximum vertex degree $\Delta = \Delta(G) \ge 1$. A vertex subset $T \subseteq V$ is an *edge-identifying vertex cover* of $G$ if:
1. $e \cap T \ne \emptyset$ for every edge $e \in E$ (i.e., $T$ is a vertex cover), and
2. $e_1 \cap T \ne e_2 \cap T$ for all distinct edges $e_1, e_2 \in E$ (identifying each edge as a $2$-element subset of $V$).
Let $\tau_{\mathrm{D}}(G)$ denote the minimum cardinality of an edge-identifying vertex cover of $G$ (well-defined since $T = V$ always qualifies).
