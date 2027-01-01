+++
title = "Adjacency spectral radius and graph proximity"
kind = "definition"
+++

## Statement

Let $G = (V, E)$ be a finite simple connected undirected graph on $n = |V| \ge 2$ vertices. For vertices $u, v \in V$, let $d_G(u, v)$ denote the shortest-path edge distance between $u$ and $v$ (with $d_G(v, v) = 0$). The *proximity* of $G$ is the minimum average distance from a vertex:
$$\pi(G) := \min_{v \in V} \frac{1}{n - 1} \sum_{u \in V} d_G(v, u).$$
Let $A(G) \in \{0, 1\}^{n \times n}$ be the symmetric adjacency matrix of $G$, and let $\lambda_1(G)$ denote its largest eigenvalue (its spectral radius).
