+++
title = "Sum of squares of the two largest adjacency eigenvalues in triangle-free graphs"
kind = "claim"

[[checks]]
id = "check-triangle-free-eigs"
kind = "falsification"
path = "checks/check-triangle-free-eigs.py"
+++

## Statement

Let $H = (W, F)$ be a finite simple undirected graph on $N = |W| \ge 3$ vertices with $e = |F|$ edges that contains no triangle (no three pairwise adjacent vertices); $H$ is not assumed connected or bipartite. Let $\mu_1(H) \ge \mu_2(H) \ge \dots \ge \mu_N(H)$ denote the eigenvalues of the adjacency matrix of $H$ arranged in nonincreasing order. Then
$$\mu_1(H)^2 + \mu_2(H)^2 \le e.$$

## Proof
