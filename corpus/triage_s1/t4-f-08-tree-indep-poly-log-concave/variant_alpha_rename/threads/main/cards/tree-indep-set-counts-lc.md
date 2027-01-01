+++
title = "Log-concavity of independent-set counts of finite trees"
kind = "claim"
+++

## Statement

For a finite simple undirected graph $H = (W, F)$, let $\beta(H)$ denote the maximum size of an independent vertex subset (a subset of $W$ containing no pair of adjacent vertices), and for each $0 \le r \le \beta(H)$, let $c_r(H)$ denote the number of independent vertex subsets of $H$ of cardinality $r$ (so $c_0(H) = 1$, $c_1(H) = |W|$, and $P(H; t) = \sum_{r=0}^{\beta(H)} c_r(H) t^r$ is the independence polynomial of $H$). Then for every finite tree $H$, the sequence $(c_0(H), c_1(H), \dots, c_{\beta(H)}(H))$ is log-concave: $c_r(H)^2 \ge c_{r-1}(H)\, c_{r+1}(H)$ for every integer $1 \le r \le \beta(H) - 1$.

## Proof
