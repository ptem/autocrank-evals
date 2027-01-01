+++
title = "Sum of squares of the two largest adjacency eigenvalues in triangle-free graphs"
kind = "claim"

[[checks]]
id = "check-triangle-free-eigs"
kind = "falsification"
path = "checks/check-triangle-free-eigs.py"
+++

## Statement

Let $G = (V, E)$ be a finite simple undirected graph on $n = |V| \ge 3$ vertices with $m = |E|$ edges that contains no triangle (no three pairwise adjacent vertices); $G$ is not assumed connected or bipartite. Let $\lambda_1(G) \ge \lambda_2(G) \ge \dots \ge \lambda_n(G)$ denote the eigenvalues of the adjacency matrix of $G$ arranged in nonincreasing order. Then
$$\lambda_1(G)^2 + \lambda_2(G)^2 \le m.$$

## Proof
