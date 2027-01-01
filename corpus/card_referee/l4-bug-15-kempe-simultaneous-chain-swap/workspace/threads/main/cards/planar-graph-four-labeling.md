+++
title = "Proper four-labeling of finite simple planar graphs"
kind = "claim"
+++

## Statement

Every finite simple planar graph $G = (V, E)$ admits a proper vertex labeling $c : V(G) \to \{1, 2, 3, 4\}$ such that $c(u) \neq c(v)$ for every edge $uv \in E(G)$.

## Proof

1. We proceed by induction on the number of vertices $n := |V(G)| \ge 1$.
2. For every graph $G$ with $n \le 4$ vertices, assigning distinct labels from $\{1, \dots, 4\}$ to all vertices produces a proper vertex labeling with no monochromatic edges, establishing the base cases.
3. Now assume $n > 4$ and that every finite simple planar graph with strictly fewer than $n$ vertices admits a proper vertex labeling using $\{1, \dots, 4\}$.
4. First we establish the edge bound $e \le 3n - 6$ for every finite simple planar graph with $n \ge 3$ vertices and $e := |E(G)|$ edges.
5. By adding edges inside non-triangular faces without creating loops or parallel edges (or by proving the bound for connected components separately), we may first verify the topological relation $n - e + f = 2$ for every connected planar drawing of a finite simple graph with $f$ faces.
6. Fix a connected planar drawing of a finite simple graph $H$ with $v \ge 1$ vertices, $e_H$ edges, and $f_H$ faces, and induct on $e_H - (v - 1) \ge 0$.
7. When $e_H = v - 1$, the connected graph $H$ is a tree: it has no cycles, so its complement in $\mathbb{R}^2$ is a single connected unbounded region ($f_H = 1$), giving $v - (v - 1) + 1 = 2$.
8. When $e_H > v - 1$, $H$ contains a simple cycle $C$; choose an edge $e_0$ lying on $C$.
9. Deleting $e_0$ keeps the graph connected (since the rest of $C$ still joins the endpoints of $e_0$) and merges the two distinct faces on opposite sides of $e_0$ (separated by the simple closed curve $C$) into a single face.
10. Thus $H - e_0$ has $v$ vertices, $e_H - 1$ edges, and $f_H - 1$ faces; by the induction hypothesis on $e_H - (v - 1)$, we get $v - (e_H - 1) + (f_H - 1) = 2$, hence $v - e_H + f_H = 2$.
11. If $G$ is disconnected, each connected component has fewer than $n$ vertices, so by the outer induction hypothesis on $n$ every component admits a proper labeling from $\{1, \dots, 4\}$, and combining them gives a proper labeling of $G$.
12. Hence assume without loss of generality that $G$ is connected with $n > 4$, and fix a planar embedding of $G$ in $\mathbb{R}^2$ with $f$ faces, so $n - e + f = 2$.
13. If $G$ contains no cycle, then $G$ is a tree with $e = n - 1 \le 3n - 6$ (since $n \ge 4$).
14. Suppose $G$ contains at least one cycle. Because $G$ is simple (no loops and no parallel edges), every closed facial walk along the boundary of any face $F$ traverses at least $3$ edges, counting any bridge twice (once on each side).
15. Indeed, if a face boundary contained only $1$ or $2$ edge-sides, either an edge would be a loop or two distinct edges would share both endpoints, contradicting simplicity (and a single bridge bounding a face with no other edges would belong to a tree component with $n = 2$, contradicting $n \ge 4$).
16. Summing the boundary length $\ell(F) \ge 3$ over all $f$ faces counts each edge at most twice (exactly twice: once for each of its two sides), yielding $3f \le \sum_F \ell(F) = 2e$.
17. Substituting $f = 2 - n + e$ from step 10 gives $3(2 - n + e) \le 2e$, which simplifies directly to $e \le 3n - 6$.
18. By the handshaking identity, $\sum_{v \in V(G)} \deg_G(v) = 2e \le 6n - 12 < 6n$.
19. Therefore the average degree of $G$ is strictly less than $6$, so $G$ possesses at least one vertex $v^* \in V(G)$ with $\deg_G(v^*) \le 5$.
20. Delete $v^*$ and its incident edges from the planar embedding of $G$ to obtain a finite simple planar graph $G' := G - v^*$ on $n - 1$ vertices with an inherited planar embedding.
21. By the outer induction hypothesis, $G'$ admits a proper vertex labeling $c : V(G') \to \{1, \dots, 4\}$.
22. Let $N(v^*)$ be the set of neighbors of $v^*$ in $G$, so $|N(v^*)| = \deg_G(v^*) \le 5$.
23. If the set of labels $\{c(w) : w \in N(v^*)\}$ has size strictly less than $4$, choose any label $a \in \{1, \dots, 4\} \setminus \{c(w) : w \in N(v^*)\}$ and extend $c$ by setting $c(v^*) := a$; since no neighbor of $v^*$ has label $a$, this yields a proper $4$-labeling of $G$.
24. Thus we may assume that all $4$ labels appear on $N(v^*)$ (in particular, $\deg_G(v^*) \ge 4$).
25. Next we recall the elementary bichromatic-component recoloring operation on $G'$.
26. For any two distinct labels $a, b \in \{1, \dots, 4\}$, let $G'_{a,b}$ denote the induced subgraph of $G'$ on the vertex subset $c^{-1}(\{a, b\}) = \{u \in V(G') : c(u) \in \{a, b\}\}$.
27. For any vertex $w \in c^{-1}(\{a, b\})$, write $H_{a,b}(w)$ for the connected component of $w$ in $G'_{a,b}$.
28. Define a modified labeling $\tilde{c} : V(G') \to \{1, \dots, 4\}$ by swapping $a$ and $b$ on $H_{a,b}(w)$ (setting $\tilde{c}(u) := b$ if $u \in H_{a,b}(w)$ with $c(u) = a$, $\tilde{c}(u) := a$ if $u \in H_{a,b}(w)$ with $c(u) = b$, and $\tilde{c}(u) := c(u)$ for all $u \notin H_{a,b}(w)$).
29. We verify that $\tilde{c}$ is a proper labeling of $G'$. Take any edge $xy \in E(G')$.
30. If neither $x$ nor $y$ lies in $H_{a,b}(w)$, then $\tilde{c}(x) = c(x) \neq c(y) = \tilde{c}(y)$.
31. If both $x$ and $y$ lie in $H_{a,b}(w)$, then since $c(x) \neq c(y)$ and both lie in $\{a, b\}$, swapping $a \leftrightarrow b$ yields $\{\tilde{c}(x), \tilde{c}(y)\} = \{a, b\}$, so $\tilde{c}(x) \neq \tilde{c}(y)$.
32. If $x \in H_{a,b}(w)$ and $y \notin H_{a,b}(w)$, then $y$ cannot belong to $c^{-1}(\{a, b\})$ (otherwise the edge $xy$ would put $y$ in the same connected component $H_{a,b}(w)$ of $G'_{a,b}$); hence $\tilde{c}(y) = c(y) \notin \{a, b\}$ while $\tilde{c}(x) \in \{a, b\}$, so $\tilde{c}(x) \neq \tilde{c}(y)$.
33. Thus swapping $a \leftrightarrow b$ on any single connected component $H_{a,b}(w)$ preserves properness of the labeling of $G'$.
34. We also record the planar separation property around $v^*$: list the neighbors of $v^*$ in cyclic clockwise order around $v^*$ in the fixed planar embedding of $G$ as $w_1, \dots, w_d$ ($d = \deg_G(v^*)$).
35. Suppose $1 \le i < j \le d$ are non-adjacent indices in the cyclic order (so at least one neighbor lies strictly clockwise between $w_i$ and $w_j$ and at least one lies strictly counterclockwise between $w_i$ and $w_j$), and suppose $P$ is a simple path in $G'$ from $w_i$ to $w_j$.
36. Adjoining the two embedded edges $v^* w_i$ and $v^* w_j$ to $P$ produces a simple closed polygonal curve $\Gamma := v^* w_i P w_j v^*$ in $\mathbb{R}^2$.
37. By the plane separation theorem for simple closed polygonal curves, $\mathbb{R}^2 \setminus \Gamma$ consists of two disjoint connected open regions (interior and exterior) with common boundary $\Gamma$.
38. In a sufficiently small disk $D_\varepsilon(v^*)$ around $v^*$ meeting $G$ only in the $d$ radial edge segments $v^* w_1, \dots, v^* w_d$, the curve $\Gamma$ enters along $w_i v^*$ and leaves along $v^* w_j$, dividing $D_\varepsilon(v^*) \setminus \Gamma$ into two open sectors on opposite sides of $\Gamma$.
39. Consequently, every neighbor $w_p$ with $i < p < j$ not lying on $P$ lies in one connected component of $\mathbb{R}^2 \setminus \Gamma$, whereas every neighbor $w_q$ with $q < i$ or $q > j$ not lying on $P$ lies in the opposite connected component of $\mathbb{R}^2 \setminus \Gamma$.
40. Therefore, any connected subgraph of $G'$ that is vertex-disjoint from $P$ cannot contain both a vertex from $\{w_p : i < p < j\}$ and a vertex from $\{w_q : q < i \text{ or } q > j\}$, because an embedded path in that subgraph would connect opposite sides of $\Gamma$ without meeting $\Gamma$, contradicting the plane separation theorem.
41. By step 24 we have $4 \le \deg_G(v^*) \le 5$ and all four labels $\{1, 2, 3, 4\}$ appear on $N(v^*)$.
42. First treat the case $\deg_G(v^*) = 4$, listing the neighbors of $v^*$ in cyclic clockwise order as $w_1, w_2, w_3, w_4$ with labels $c(w_1) = 1$, $c(w_2) = 2$, $c(w_3) = 3$, and $c(w_4) = 4$ after relabeling the palette.
43. Examine the bichromatic component $H_{1,3}(w_1)$ in $G'_{1,3}$.
44. If $w_3 \notin H_{1,3}(w_1)$, then swapping labels $1 \leftrightarrow 3$ on $H_{1,3}(w_1)$ yields a proper $4$-labeling $\tilde{c}$ of $G'$ (by step 33) with $\tilde{c}(w_1) = 3$, while $\tilde{c}(w_2) = 2$, $\tilde{c}(w_3) = 3$, and $\tilde{c}(w_4) = 4$ remain unchanged.
45. Setting $\tilde{c}(v^*) := 1$ then extends $\tilde{c}$ to a proper $4$-labeling of $G$.
46. Suppose instead that $w_3 \in H_{1,3}(w_1)$, so there is a simple path $P_{13}$ in $G'_{1,3}$ joining $w_1$ to $w_3$.
47. Because every vertex of $P_{13}$ carries label $1$ or $3$, the subgraph $G'_{2,4}$ is completely vertex-disjoint from $P_{13}$.
48. By step 40 applied to the non-adjacent cyclic indices $i = 1, j = 3$, the connected component $H_{2,4}(w_2)$ of $G'_{2,4}$ cannot contain $w_4$.
49. Swapping labels $2 \leftrightarrow 4$ on $H_{2,4}(w_2)$ therefore leaves $w_1, w_3, w_4$ unchanged and changes $w_2$ to label $4$, allowing us to set $\tilde{c}(v^*) := 2$ to complete the case $\deg_G(v^*) = 4$.
50. Now treat the remaining case $\deg_G(v^*) = 5$, listing the neighbors of $v^*$ in cyclic clockwise order as $w_1, w_2, w_3, w_4, w_5$.
51. Since five neighbors use all four labels $\{1, 2, 3, 4\}$, exactly one label is repeated on $N(v^*)$; after permuting the palette labels, assume label $1$ appears twice and labels $2, 3, 4$ each appear once.
52. Up to cyclic rotation and reflection of the embedding around $v^*$, there are two cyclic patterns for $(c(w_1), c(w_2), c(w_3), c(w_4), c(w_5))$: adjacent repeats $(1, 1, 2, 3, 4)$ or non-adjacent repeats $(1, 2, 1, 3, 4)$.
53. Subcase 5a: $(c(w_1), c(w_2), c(w_3), c(w_4), c(w_5)) = (1, 1, 2, 3, 4)$.
54. Consider $H_{2,4}(w_3)$ in $G'_{2,4}$. If $w_5 \notin H_{2,4}(w_3)$, swapping $2 \leftrightarrow 4$ on $H_{2,4}(w_3)$ changes $w_3$ to $4$ without altering $w_1, w_2, w_4, w_5$, freeing label $2$ for $v^*$.
55. Otherwise $w_5 \in H_{2,4}(w_3)$, giving a simple path $P_{24}$ in $G'_{2,4}$ from $w_3$ to $w_5$.
56. Because $P_{24}$ uses only labels $2$ and $4$, the subgraph $G'_{1,3}$ is vertex-disjoint from $P_{24}$.
57. By step 40 applied to $i = 3, j = 5$, the path $P_{24}$ separates $w_4$ from $\{w_1, w_2\}$, so $H_{1,3}(w_4)$ contains neither $w_1$ nor $w_2$.
58. Swapping $1 \leftrightarrow 3$ on $H_{1,3}(w_4)$ changes $w_4$ to $1$ while leaving $w_1, w_2, w_3, w_5$ unchanged, freeing label $3$ for $v^*$ and completing Subcase 5a.
59. Subcase 5b: $(c(w_1), c(w_2), c(w_3), c(w_4), c(w_5)) = (1, 2, 1, 3, 4)$.
60. Consider $H_{2,3}(w_2)$ in $G'_{2,3}$. If $w_4 \notin H_{2,3}(w_2)$, swapping $2 \leftrightarrow 3$ on $H_{2,3}(w_2)$ changes $w_2$ to $3$ without altering $w_1, w_3, w_4, w_5$, freeing label $2$ for $v^*$.
61. Similarly, consider $H_{2,4}(w_2)$ in $G'_{2,4}$. If $w_5 \notin H_{2,4}(w_2)$, swapping $2 \leftrightarrow 4$ on $H_{2,4}(w_2)$ changes $w_2$ to $4$ without altering $w_1, w_3, w_4, w_5$, freeing label $2$ for $v^*$.
62. Assume now that $w_4 \in H_{2,3}(w_2)$ and $w_5 \in H_{2,4}(w_2)$.
63. Then $G'_{2,3}$ contains a simple path $P_{23}$ from $w_2$ to $w_4$, and $G'_{2,4}$ contains a simple path $P_{24}$ from $w_2$ to $w_5$.
64. Because every vertex of $P_{23}$ has label $2$ or $3$, the subgraph $G'_{1,4}$ is vertex-disjoint from $P_{23}$.
65. Applying step 40 to $P_{23}$ (indices $i = 2, j = 4$), the connected component $H_{1,4}(w_3)$ is separated from $\{w_1, w_5\}$ and therefore contains neither $w_1$ nor $w_5$.
66. Symmetrically, because every vertex of $P_{24}$ has label $2$ or $4$, the subgraph $G'_{1,3}$ is vertex-disjoint from $P_{24}$.
67. Applying step 40 to $P_{24}$ (indices $i = 2, j = 5$), the connected component $H_{1,3}(w_1)$ is separated from $\{w_3, w_4\}$ and therefore contains neither $w_3$ nor $w_4$.
68. Now perform the label swap $1 \leftrightarrow 4$ on $H_{1,4}(w_3)$ to obtain a proper $4$-labeling $c_1$ of $G'$; by step 65, this changes the label of $w_3$ from $1$ to $4$ while leaving $c_1(w_1) = 1$, $c_1(w_2) = 2$, $c_1(w_4) = 3$, and $c_1(w_5) = 4$.
69. Next perform the label swap $1 \leftrightarrow 3$ on the component $H_{1,3}(w_1)$ (taken from step 67) to obtain a modified labeling $c_2$ of $G'$.
70. Because $H_{1,3}(w_1)$ is separated from $\{w_3, w_4\}$ by $P_{24}$ (step 67) and uses only labels $1$ and $3$ (leaving $w_2$ and $w_5$ untouched), this second swap changes the label of $w_1$ from $1$ to $3$ while preserving $c_2(w_2) = 2$, $c_2(w_3) = 4$, $c_2(w_4) = 3$, and $c_2(w_5) = 4$.
71. Moreover, by step 33 applied to each bichromatic component swap, $c_2$ remains a proper $4$-labeling of $G'$.
72. Under $c_2$, the labels appearing on $N(v^*)$ are $\{2, 3, 4\}$, so label $1$ is unused on $N(v^*)$.
73. Setting $c_2(v^*) := 1$ extends $c_2$ to a proper $4$-labeling of $G$ in Subcase 5b as well.
74. This exhausts all degree cases for $v^*$ and completes the induction on $n = |V(G)|$.
