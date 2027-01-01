+++
title = "Maximum-Degree Coloring Bound"
kind = "claim"
deps = ["main/def-proper-coloring"]
+++

## Statement
Let $G$ be a finite simple graph with maximum vertex degree $\Delta(G)$.
Then $\chi(G) \le \Delta(G) + 1$.

## Proof
Order the vertices arbitrarily and assign each vertex the smallest color in $\{1, \dots, \Delta(G) + 1\}$ not used by its previously colored neighbors.
