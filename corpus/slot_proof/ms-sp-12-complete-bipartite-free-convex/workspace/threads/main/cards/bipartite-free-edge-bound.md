+++
title = "Edge Upper Bound for Complete-Bipartite-Free Graphs"
kind = "claim"
deps = ["main/star-double-count-convex", "main/piecewise-binomial-convex", "main/falling-factorial-estimates"]
+++

## Statement
Let $2 \le s \le t$ be integers, and let $G = (V, E)$ be a simple graph on $n \ge 1$ vertices containing no copy of $K_{s, t}$. Then $e(G) \le \frac{1}{2}(t - 1)^{1/s} n^{2 - 1/s} + \frac{s - 1}{2} n$.

## Proof
Apply convex averaging to the convex extension $f_s$ on the vertex degrees, combine with star double-counting and falling-factorial bounds, and solve for the average degree $\bar{d} = 2e(G)/n$.
