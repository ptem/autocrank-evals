+++
title = "Signed path distance and signed distance sum of a tree"
kind = "definition"
+++

## Statement

Let $T = (V, E)$ be a finite tree on $n = |V| \ge 2$ vertices equipped with an edge-signing $\sigma : E \to \{-1, +1\}$. For any two vertices $u, v \in V$, let $P_{uv}$ denote the unique path between $u$ and $v$ in $T$, and define their *signed distance* by
$$d_\sigma(u, v) := \left|\sum_{e \in P_{uv}} \sigma(e)\right|.$$
The *signed distance sum* of $(T, \sigma)$ is the sum over all unordered pairs of vertices:
$$W_\sigma(T) := \sum_{\{u, v\} \subseteq V} d_\sigma(u, v).$$
