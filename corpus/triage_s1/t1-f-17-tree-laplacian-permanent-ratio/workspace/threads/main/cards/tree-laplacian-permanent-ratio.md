+++
title = "Exponential upper bound on the normalized Laplacian permanent of odd-order trees"
kind = "claim"

[[checks]]
id = "check-tree-lap-ratio"
kind = "falsification"
path = "checks/check-tree-lap-ratio.py"
+++

## Statement

For a finite simple graph $G = (V, E)$ without isolated vertices, let $L(G) = D(G) - A(G)$ be its Laplacian matrix and define its normalized Laplacian permanent by
$$\pi(G) := \frac{\operatorname{per}(L(G))}{\prod_{v \in V} \deg(v)}.$$
Then for every tree $T$ on an odd number $n \ge 3$ of vertices,
$$\pi(T) \le 2\left(\frac{3}{2}\right)^{(n - 3)/2}.$$

## Proof
