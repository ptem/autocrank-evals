+++
title = "Equality of product topology and cell-weak topology for arbitrary CW complexes"
kind = "claim"
sources = ["ref-top#cw-products"]
+++

## Statement

Let $X$ and $Y$ be arbitrary CW complexes (with no countability or local-finiteness assumptions). Then the standard product topology on $X \times Y$ coincides with the CW weak topology (in which a subset $U \subseteq X \times Y$ is open if and only if $U \cap (K \times L)$ is open in the product topology of $K \times L$ for every pair of finite subcomplexes $K \subseteq X$ and $L \subseteq Y$).

## Proof

1. Every subset open in the product topology on $X \times Y$ intersects each $K \times L$ in an open subset of $K \times L$ (since the inclusion $K \times L \hookrightarrow X \times Y$ is continuous), so the CW weak topology is always at least as fine as the product topology.
2. Conversely, let $U \subseteq X \times Y$ be open in the CW weak topology, and fix a point $(x_0, y_0) \in U$. We seek open neighborhoods $V \ni x_0$ in $X$ and $W \ni y_0$ in $Y$ such that $V \times W \subseteq U$.
3. For every pair of finite subcomplexes $K \subseteq X$ with $x_0 \in K$ and $L \subseteq Y$ with $y_0 \in L$, Lemma 1.0 of `ref-top#cw-products` shows that $U \cap (K \times L)$ is open in the product topology on $K \times L$. Hence there exist open subsets $V_{K, L} \subseteq K$ containing $x_0$ and $W_{K, L} \subseteq L$ containing $y_0$ such that $V_{K, L} \times W_{K, L} \subseteq U \cap (K \times L)$.
4. Define $V := \bigcup_{K \ni x_0} \bigcup_{L \ni y_0} V_{K, L} \subseteq X$ and $W := \bigcup_{K \ni x_0} \bigcup_{L \ni y_0} W_{K, L} \subseteq Y$. Since each $V_{K, L}$ is open in $K$ and $X$ carries the weak topology with respect to its finite subcomplexes, $V$ is open in $X$ (and similarly $W$ is open in $Y$), with $(x_0, y_0) \in V \times W$.
5. Because $V_{K, L} \times W_{K, L} \subseteq U$ for every pair $(K, L)$, taking the union over all $(K, L)$ gives $V \times W = \bigcup_{K, L} (V_{K, L} \times W_{K, L}) \subseteq U$, proving that $U$ is open in the product topology on $X \times Y$.
