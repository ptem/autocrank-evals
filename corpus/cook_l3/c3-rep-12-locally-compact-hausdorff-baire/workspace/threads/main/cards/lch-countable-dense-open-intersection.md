+++
title = "Density of countable intersections of open dense sets in a locally compact Hausdorff space"
kind = "claim"
deps = ["compact-hausdorff-nested-intersection", "compact-hausdorff-regularity"]
+++

## Statement

Let $X$ be a locally compact Hausdorff topological space (meaning $X$ is Hausdorff and for every $x \in X$ there exist an open set $O \subseteq X$ and a compact set $C \subseteq X$ with $x \in O \subseteq C$). If $(U_n)_{n=1}^\infty$ is a sequence of open dense subsets of $X$, then $\bigcap_{n=1}^\infty U_n$ is dense in $X$.

## Proof

1. To prove that $\bigcap_{n=1}^\infty U_n$ is dense in $X$, fix an arbitrary nonempty open subset $V_0 \subseteq X$; we must show $V_0 \cap \bigcap_{n=1}^\infty U_n \neq \emptyset$.
2. Suppose we can prove the local shrinking property: for every open set $V \subseteq X$ and every point $x \in V$, there exist an open set $W \subseteq X$ and a compact set $K \subseteq X$ such that $x \in W \subseteq K \subseteq V$.
3. Granting step 2, construct inductively nonempty open sets $W_n$ and compact sets $K_n$ ($n \ge 1$) as follows: since $U_1$ is dense and $V_0$ is nonempty open, pick $x_1 \in V_0 \cap U_1$ and obtain open $W_1$ and compact $K_1$ with $x_1 \in W_1 \subseteq K_1 \subseteq V_0 \cap U_1$.
4. Given nonempty open $W_n \subseteq K_n$, density of $U_{n+1}$ gives $x_{n+1} \in W_n \cap U_{n+1}$, and step 2 yields open $W_{n+1}$ and compact $K_{n+1}$ with $x_{n+1} \in W_{n+1} \subseteq K_{n+1} \subseteq W_n \cap U_{n+1} \subseteq K_n \cap U_{n+1}$.
5. Then $K_1 \supseteq K_2 \supseteq \dots$ is a nested sequence of nonempty compact subsets of the Hausdorff space $X$, so `compact-hausdorff-nested-intersection` produces a point $y \in \bigcap_{n=1}^\infty K_n \subseteq V_0 \cap \bigcap_{n=1}^\infty U_n$.
6. Note that `compact-hausdorff-regularity` applies only to compact Hausdorff spaces rather than directly to $X$, and intersecting a compact neighborhood $C$ with an open set $V$ need not preserve compactness; proving the local shrinking property of step 2 rigorously from the local-compactness hypothesis and `compact-hausdorff-regularity` remains to be completed.
