+++
title = "Proper list coloring of bipartite graphs from two-element color lists"
kind = "claim"

[[checks]]
id = "check-bipartite-two-list"
kind = "falsification"
path = "checks/check-bipartite-two-list.py"
desc = "Verify 2-list colorability across all bipartite graphs on n <= 5, exhaustive K_{2,3}, trees (n <= 8), and even cycles"
+++

## Statement

Let $G = (V, E)$ be a finite simple bipartite graph (meaning $V$ can be partitioned into two independent sets). Suppose every vertex $v \in V$ is assigned a list $L(v)$ consisting of $2$ distinct colors. Then there always exists a proper vertex coloring $c : V \to \bigcup_{v \in V} L(v)$ such that $c(v) \in L(v)$ for every $v \in V$ and $c(u) \neq c(v)$ for every edge $\{u, v\} \in E$.

## Proof
