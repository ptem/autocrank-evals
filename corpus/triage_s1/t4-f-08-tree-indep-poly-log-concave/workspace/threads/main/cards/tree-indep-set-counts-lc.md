+++
title = "Log-concavity of independent-set counts of finite trees"
kind = "claim"
+++

## Statement

For a finite simple undirected graph $G = (V, E)$, let $\alpha(G)$ denote the maximum size of an independent vertex subset (a subset of $V$ containing no pair of adjacent vertices), and for each $0 \le k \le \alpha(G)$, let $s_k(G)$ denote the number of independent vertex subsets of $G$ of cardinality $k$ (so $s_0(G) = 1$, $s_1(G) = |V|$, and $I(G; x) = \sum_{k=0}^{\alpha(G)} s_k(G) x^k$ is the independence polynomial of $G$). Then for every finite tree $T$, the sequence $(s_0(T), s_1(T), \dots, s_{\alpha(T)}(T))$ is log-concave: $s_k(T)^2 \ge s_{k-1}(T)\, s_{k+1}(T)$ for every integer $1 \le k \le \alpha(T) - 1$.

## Proof
