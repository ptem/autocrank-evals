+++
title = "Minimum average neighbor degree versus smallest distance-matrix eigenvalue in girth-five graphs"
kind = "claim"

[[checks]]
id = "check-girth-five-dist-eig"
kind = "falsification"
path = "checks/check-girth-five-dist-eig.py"
+++

## Statement

Let $G = (V, E)$ be a finite simple connected undirected graph on $n \ge 3$ vertices with girth at least $5$ (so $G$ contains neither a $3$-cycle nor a $4$-cycle). Let $D(G) \in \mathbb{R}^{n \times n}$ denote the shortest-path distance matrix of $G$ ($D_{uv} = d_G(u, v)$) with smallest eigenvalue $\lambda_{\min}(D(G)) < 0$, and define the minimum average neighbor degree
$$\delta^*(G) := \min_{v \in V} \frac{1}{\deg(v)} \sum_{u \sim v} \deg(u).$$
Then $\delta^*(G) \le -\lambda_{\min}(D(G))$.

## Proof
