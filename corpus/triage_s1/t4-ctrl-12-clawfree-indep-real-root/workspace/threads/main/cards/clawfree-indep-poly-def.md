+++
title = "Claw-free graphs and the independence polynomial"
kind = "definition"
+++

## Statement

A finite simple undirected graph $G = (V, E)$ is *claw-free* if no four distinct vertices $u, v_1, v_2, v_3 \in V$ induce the star $K_{1,3}$ (i.e., whenever $u$ is adjacent to all three of $v_1, v_2, v_3$, at least one pair among $\{v_1, v_2, v_3\}$ is also adjacent in $G$). For each integer $k \ge 0$, let $s_k(G)$ denote the number of independent vertex subsets of $G$ of size $k$ (with $s_0(G) = 1$), and define the *independence polynomial* $I(G; x) := \sum_{k=0}^{|V|} s_k(G) x^k \in \mathbb{Z}[x]$.
