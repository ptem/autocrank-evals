+++
title = "Structural decomposition of square-free odd-hole-free graphs without long prisms or length-1 rungs"
kind = "claim"
deps = ["square-free-flat-prism-def"]
+++

## Statement

Let $G$ be a finite simple square-free odd-hole-free graph. Assume that $G$ contains **no prism with all rungs of length at least $2$** (no long prism) AND **no prism with a rung of length $1$** (equivalently, $G$ is completely prism-free). Then at least one of the following holds:
1. $G$ is a complete graph;
2. $G$ contains an even pair; or
3. $G$ admits a clique cutset (a clique $K \subset V(G)$ such that $G - K$ is disconnected).

## Proof

1. Suppose $G$ is a finite simple square-free odd-hole-free graph that contains no prism (neither long nor short-rung), is not complete, and has no clique cutset.
2. Observe first that $G$ contains no antihole $\overline{C_m}$ of length $m \ge 6$: indexing the vertices of $C_m$ cyclically as $v_0, v_1, \dots, v_{m-1}$, the four vertices $\{v_0, v_3, v_1, v_4\}$ have non-edges $v_0 v_1$ and $v_3 v_4$ in $\overline{C_m}$ while all four pairs $v_0 v_3, v_3 v_1, v_1 v_4, v_4 v_0$ are edges (since $m \ge 6$ ensures cyclic distances at least $2$), forming an induced $C_4$ in $\overline{C_m}$ and contradicting square-freeness of $G$.
3. Likewise $G$ contains no odd hole $C_{2k+1}$ ($k \ge 2$) and in particular no $\overline{C_5} \cong C_5$, by the odd-hole-free hypothesis.
4. Hence $G$ is a non-complete odd-hole-free graph containing no prism and no antihole $\overline{C_m}$ for any $m \ge 5$.
5. By the even-pair theorem for prism-free, antihole-free odd-hole-free graphs (every non-complete odd-hole-free graph with no prism and no antihole $\overline{C_m}$ for $m \ge 5$ admits an even pair), $G$ contains an even pair, yielding outcome (2).
