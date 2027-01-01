+++
title = "Log-concavity of connected vertex-partition counts of a connected graph"
kind = "claim"
deps = ["connected-vertex-partition-def"]
+++

## Statement

Using the connected vertex-partition counts $W_k(G)$ from `connected-vertex-partition-def`, for every finite simple connected undirected graph $G = (V, E)$ on $n \ge 3$ vertices and every integer $k \in \{1, \dots, n - 2\}$, the sequence $(W_0(G), W_1(G), \dots, W_{n-1}(G))$ is log-concave:
$$W_k(G)^2 \ge W_{k-1}(G)\, W_{k+1}(G).$$

## Proof
