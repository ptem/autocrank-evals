+++
title = "Log-concavity of connected vertex-partition counts of a connected graph"
kind = "claim"
deps = ["connected-vertex-partition-def"]
+++

## Statement

Using the connected vertex-partition counts $N_r(H)$ from `connected-vertex-partition-def`, for every finite simple connected undirected graph $H = (U, F)$ on $m \ge 3$ vertices and every integer $r \in \{1, \dots, m - 2\}$, the sequence $(N_0(H), N_1(H), \dots, N_{m-1}(H))$ is log-concave:
$$N_r(H)^2 \ge N_{r-1}(H)\, N_{r+1}(H).$$

## Proof
