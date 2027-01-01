+++
title = "Triangulations of Convex Polygons"
kind = "claim"
deps = []
+++

## Statement
For every integer $m \ge 1$, the number of triangulations of a labeled convex $(m + 2)$-gon by $m - 1$ noncrossing diagonals equals $C_m := \frac{1}{m + 1}\binom{2m}{m}$.

## Proof
Fix a distinguished base edge $e_0$ of the $(m + 2)$-gon. Every triangulation determines a unique triangle containing $e_0$, whose third vertex splits the remaining polygon into a left $(k + 2)$-gon and a right $(m - 1 - k + 2)$-gon for a unique $k \in \{0, 1, \dots, m - 1\}$ (where a $2$-gon is a single edge with $T_0 = 1$ triangulation). Thus the triangulation count $T_m$ satisfies $T_0 = 1$ and $T_m = \sum_{k=0}^{m-1} T_k T_{m-1-k}$ for $m \ge 1$. Its generating series $F(x) = \sum_{m \ge 0} T_m x^m$ satisfies $x F(x)^2 - F(x) + 1 = 0$ with $F(0) = 1$, hence $F(x) = \frac{1 - \sqrt{1 - 4x}}{2x} = \sum_{m \ge 0} \frac{1}{m+1}\binom{2m}{m} x^m$, giving $T_m = C_m$.
