+++
title = "Alternating-path lower bound for the signed distance sum of a tree"
kind = "claim"
deps = ["signed-tree-distance-sum-def"]
+++

## Statement

Using the signed distance sum $W_\sigma(T)$ from `signed-tree-distance-sum-def`, note that the path $P_n$ with alternating $+1, -1$ edge signs achieves $W_\sigma(P_n) = \lfloor n^2 / 4 \rfloor$. Then for every integer $n \ge 2$, every tree $T$ on $n$ vertices, and every edge-signing $\sigma : E(T) \to \{-1, +1\}$,
$$W_\sigma(T) \ge \left\lfloor \frac{n^2}{4} \right\rfloor.$$

## Proof
