+++
title = "Open product-neighborhood covering of a compact slice"
kind = "claim"
+++

## Statement

Let $X$ and $K$ be topological spaces with $K$ compact, let $x_0 \in X$, and let $N \subseteq X \times K$ be an open set containing the slice $\{x_0\} \times K$. Then there exists an open neighborhood $W \subseteq X$ of $x_0$ such that $W \times K \subseteq N$.

## Proof

1. For each $y \in K$, because $(x_0, y) \in N$ and $N$ is open in the product topology, choose open neighborhoods $U_y \subseteq X$ of $x_0$ and $V_y \subseteq K$ of $y$ such that $U_y \times V_y \subseteq N$.
2. Because $\{V_y : y \in K\}$ is an open cover of the compact space $K$, extract a finite subcover $V_{y_1}, \dots, V_{y_r}$.
3. Set $W := \bigcap_{j=1}^r U_{y_j}$; then $W$ is an open neighborhood of $x_0$ in $X$, and $W \times K = \bigcup_{j=1}^r (W \times V_{y_j}) \subseteq \bigcup_{j=1}^r (U_{y_j} \times V_{y_j}) \subseteq N$.
