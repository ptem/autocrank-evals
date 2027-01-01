+++
title = "Claw-free graphs and the independence polynomial"
kind = "definition"
+++

## Statement

A finite simple undirected graph $H = (W, F)$ is *claw-free* if no four distinct vertices $a, b_1, b_2, b_3 \in W$ induce the star $K_{1,3}$ (i.e., whenever $a$ is adjacent to all three of $b_1, b_2, b_3$, at least one pair among $\{b_1, b_2, b_3\}$ is also adjacent in $H$). For each integer $r \ge 0$, let $c_r(H)$ denote the number of independent vertex subsets of $H$ of size $r$ (with $c_0(H) = 1$), and define the *independence polynomial* $P(H; t) := \sum_{r=0}^{|W|} c_r(H) t^r \in \mathbb{Z}[t]$.
