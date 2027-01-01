+++
title = "Proper four-labeling of finite simple planar graphs"
kind = "claim"
+++

## Statement

Every finite simple planar graph $K = (U, A)$ admits a proper vertex labeling $g : U(K) \to \{1, 2, 3, 4\}$ such that $g(u) \neq g(v)$ for every edge $uv \in A(K)$.

## Proof

1. We proceed by induction on the number of vertices $n := |U(K)| \ge 1$.
2. For every graph $K$ with $n \le 4$ vertices, assigning distinct labels from $\{1, \dots, 4\}$ to all vertices produces a proper vertex labeling with no monochromatic edges, establishing the base cases.
3. Now assume $n > 4$ and that every finite simple planar graph with strictly fewer than $n$ vertices admits a proper vertex labeling using $\{1, \dots, 4\}$.
4. First we establish the edge bound $e \le 3n - 6$ for every finite simple planar graph with $n \ge 3$ vertices and $e := |A(K)|$ edges.
5. By adding edges inside non-triangular faces without creating loops or parallel edges (or by proving the bound for connected components separately), we may first verify the topological relation $n - e + f = 2$ for every connected planar drawing of a finite simple graph with $f$ faces.
6. Fix a connected planar drawing of a finite simple graph $M$ with $v \ge 1$ vertices, $e_M$ edges, and $f_M$ faces, and induct on $e_M - (v - 1) \ge 0$.
7. When $e_M = v - 1$, the connected graph $M$ is a tree: it has no cycles, so its complement in $\mathbb{R}^2$ is a single connected unbounded region ($f_M = 1$), giving $v - (v - 1) + 1 = 2$.
8. When $e_M > v - 1$, $M$ contains a simple cycle $C$; choose an edge $e_0$ lying on $C$.
9. Deleting $e_0$ keeps the graph connected (since the rest of $C$ still joins the endpoints of $e_0$) and merges the two distinct faces on opposite sides of $e_0$ (separated by the simple closed curve $C$) into a single face.
10. Thus $M - e_0$ has $v$ vertices, $e_M - 1$ edges, and $f_M - 1$ faces; by the induction hypothesis on $e_M - (v - 1)$, we get $v - (e_M - 1) + (f_M - 1) = 2$, hence $v - e_M + f_M = 2$.
11. If $K$ is disconnected, each connected component has fewer than $n$ vertices, so by the outer induction hypothesis on $n$ every component admits a proper labeling from $\{1, \dots, 4\}$, and combining them gives a proper labeling of $K$.
12. Hence assume without loss of generality that $K$ is connected with $n > 4$, and fix a planar embedding of $K$ in $\mathbb{R}^2$ with $f$ faces, so $n - e + f = 2$.
13. If $K$ contains no cycle, then $K$ is a tree with $e = n - 1 \le 3n - 6$ (since $n \ge 4$).
14. Suppose $K$ contains at least one cycle. Because $K$ is simple (no loops and no parallel edges), every closed facial walk along the boundary of any face $F$ traverses at least $3$ edges, counting any bridge twice (once on each side).
15. Indeed, if a face boundary contained only $1$ or $2$ edge-sides, either an edge would be a loop or two distinct edges would share both endpoints, contradicting simplicity (and a single bridge bounding a face with no other edges would belong to a tree component with $n = 2$, contradicting $n \ge 4$).
16. Summing the boundary length $\ell(F) \ge 3$ over all $f$ faces counts each edge at most twice (exactly twice: once for each of its two sides), yielding $3f \le \sum_F \ell(F) = 2e$.
17. Substituting $f = 2 - n + e$ from step 10 gives $3(2 - n + e) \le 2e$, which simplifies directly to $e \le 3n - 6$.
18. By the handshaking identity, $\sum_{v \in U(K)} \deg_K(v) = 2e \le 6n - 12 < 6n$.
19. Therefore the average degree of $K$ is strictly less than $6$, so $K$ possesses at least one vertex $v^* \in U(K)$ with $\deg_K(v^*) \le 5$.
20. Delete $v^*$ and its incident edges from the planar embedding of $K$ to obtain a finite simple planar graph $K' := K - v^*$ on $n - 1$ vertices with an inherited planar embedding.
21. By the outer induction hypothesis, $K'$ admits a proper vertex labeling $g : U(K') \to \{1, \dots, 4\}$.
22. Let $R(v^*)$ be the set of neighbors of $v^*$ in $K$, so $|R(v^*)| = \deg_K(v^*) \le 5$.
23. If the set of labels $\{g(z) : z \in R(v^*)\}$ has size strictly less than $4$, choose any label $r \in \{1, \dots, 4\} \setminus \{g(z) : z \in R(v^*)\}$ and extend $g$ by setting $g(v^*) := r$; since no neighbor of $v^*$ has label $r$, this yields a proper $4$-labeling of $K$.
24. Thus we may assume that all $4$ labels appear on $R(v^*)$ (in particular, $\deg_K(v^*) \ge 4$).
25. Next we recall the elementary bichromatic-component recoloring operation on $K'$.
26. For any two distinct labels $r, s \in \{1, \dots, 4\}$, let $K'_{r,s}$ denote the induced subgraph of $K'$ on the vertex subset $g^{-1}(\{r, s\}) = \{u \in U(K') : g(u) \in \{r, s\}\}$.
27. For any vertex $z \in g^{-1}(\{r, s\})$, write $M_{r,s}(z)$ for the connected component of $z$ in $K'_{r,s}$.
28. Define a modified labeling $\tilde{g} : U(K') \to \{1, \dots, 4\}$ by swapping $r$ and $s$ on $M_{r,s}(z)$ (setting $\tilde{g}(u) := s$ if $u \in M_{r,s}(z)$ with $g(u) = r$, $\tilde{g}(u) := r$ if $u \in M_{r,s}(z)$ with $g(u) = s$, and $\tilde{g}(u) := g(u)$ for all $u \notin M_{r,s}(z)$).
29. We verify that $\tilde{g}$ is a proper labeling of $K'$. Take any edge $xy \in A(K')$.
30. If neither $x$ nor $y$ lies in $M_{r,s}(z)$, then $\tilde{g}(x) = g(x) \neq g(y) = \tilde{g}(y)$.
31. If both $x$ and $y$ lie in $M_{r,s}(z)$, then since $g(x) \neq g(y)$ and both lie in $\{r, s\}$, swapping $r \leftrightarrow s$ yields $\{\tilde{g}(x), \tilde{g}(y)\} = \{r, s\}$, so $\tilde{g}(x) \neq \tilde{g}(y)$.
32. If $x \in M_{r,s}(z)$ and $y \notin M_{r,s}(z)$, then $y$ cannot belong to $g^{-1}(\{r, s\})$ (otherwise the edge $xy$ would put $y$ in the same connected component $M_{r,s}(z)$ of $K'_{r,s}$); hence $\tilde{g}(y) = g(y) \notin \{r, s\}$ while $\tilde{g}(x) \in \{r, s\}$, so $\tilde{g}(x) \neq \tilde{g}(y)$.
33. Thus swapping $r \leftrightarrow s$ on any single connected component $M_{r,s}(z)$ preserves properness of the labeling of $K'$.
34. We also record the planar separation property around $v^*$: list the neighbors of $v^*$ in cyclic clockwise order around $v^*$ in the fixed planar embedding of $K$ as $z_1, \dots, z_d$ ($d = \deg_K(v^*)$).
35. Suppose $1 \le i < j \le d$ are non-adjacent indices in the cyclic order (so at least one neighbor lies strictly clockwise between $z_i$ and $z_j$ and at least one lies strictly counterclockwise between $z_i$ and $z_j$), and suppose $Q$ is a simple path in $K'$ from $z_i$ to $z_j$.
36. Adjoining the two embedded edges $v^* z_i$ and $v^* z_j$ to $Q$ produces a simple closed polygonal curve $\Lambda := v^* z_i Q z_j v^*$ in $\mathbb{R}^2$.
37. By the plane separation theorem for simple closed polygonal curves, $\mathbb{R}^2 \setminus \Lambda$ consists of two disjoint connected open regions (interior and exterior) with common boundary $\Lambda$.
38. In a sufficiently small disk $D_\delta(v^*)$ around $v^*$ meeting $K$ only in the $d$ radial edge segments $v^* z_1, \dots, v^* z_d$, the curve $\Lambda$ enters along $z_i v^*$ and leaves along $v^* z_j$, dividing $D_\delta(v^*) \setminus \Lambda$ into two open sectors on opposite sides of $\Lambda$.
39. Consequently, every neighbor $z_p$ with $i < p < j$ not lying on $Q$ lies in one connected component of $\mathbb{R}^2 \setminus \Lambda$, whereas every neighbor $z_q$ with $q < i$ or $q > j$ not lying on $Q$ lies in the opposite connected component of $\mathbb{R}^2 \setminus \Lambda$.
40. Therefore, any connected subgraph of $K'$ that is vertex-disjoint from $Q$ cannot contain both a vertex from $\{z_p : i < p < j\}$ and a vertex from $\{z_q : q < i \text{ or } q > j\}$, because an embedded path in that subgraph would connect opposite sides of $\Lambda$ without meeting $\Lambda$, contradicting the plane separation theorem.
41. By step 24 we have $4 \le \deg_K(v^*) \le 5$ and all four labels $\{1, 2, 3, 4\}$ appear on $R(v^*)$.
42. First treat the case $\deg_K(v^*) = 4$, listing the neighbors of $v^*$ in cyclic clockwise order as $z_1, z_2, z_3, z_4$ with labels $g(z_1) = 1$, $g(z_2) = 2$, $g(z_3) = 3$, and $g(z_4) = 4$ after relabeling the palette.
43. Examine the bichromatic component $M_{1,3}(z_1)$ in $K'_{1,3}$.
44. If $z_3 \notin M_{1,3}(z_1)$, then swapping labels $1 \leftrightarrow 3$ on $M_{1,3}(z_1)$ yields a proper $4$-labeling $\tilde{g}$ of $K'$ (by step 33) with $\tilde{g}(z_1) = 3$, while $\tilde{g}(z_2) = 2$, $\tilde{g}(z_3) = 3$, and $\tilde{g}(z_4) = 4$ remain unchanged.
45. Setting $\tilde{g}(v^*) := 1$ then extends $\tilde{g}$ to a proper $4$-labeling of $K$.
46. Suppose instead that $z_3 \in M_{1,3}(z_1)$, so there is a simple path $Q_{13}$ in $K'_{1,3}$ joining $z_1$ to $z_3$.
47. Because every vertex of $Q_{13}$ carries label $1$ or $3$, the subgraph $K'_{2,4}$ is completely vertex-disjoint from $Q_{13}$.
48. By step 40 applied to the non-adjacent cyclic indices $i = 1, j = 3$, the connected component $M_{2,4}(z_2)$ of $K'_{2,4}$ cannot contain $z_4$.
49. Swapping labels $2 \leftrightarrow 4$ on $M_{2,4}(z_2)$ therefore leaves $z_1, z_3, z_4$ unchanged and changes $z_2$ to label $4$, allowing us to set $\tilde{g}(v^*) := 2$ to complete the case $\deg_K(v^*) = 4$.
50. Now treat the remaining case $\deg_K(v^*) = 5$, listing the neighbors of $v^*$ in cyclic clockwise order as $z_1, z_2, z_3, z_4, z_5$.
51. Since five neighbors use all four labels $\{1, 2, 3, 4\}$, exactly one label is repeated on $R(v^*)$; after permuting the palette labels, assume label $1$ appears twice and labels $2, 3, 4$ each appear once.
52. Up to cyclic rotation and reflection of the embedding around $v^*$, there are two cyclic patterns for $(g(z_1), g(z_2), g(z_3), g(z_4), g(z_5))$: adjacent repeats $(1, 1, 2, 3, 4)$ or non-adjacent repeats $(1, 2, 1, 3, 4)$.
53. Subcase 5a: $(g(z_1), g(z_2), g(z_3), g(z_4), g(z_5)) = (1, 1, 2, 3, 4)$.
54. Consider $M_{2,4}(z_3)$ in $K'_{2,4}$. If $z_5 \notin M_{2,4}(z_3)$, swapping $2 \leftrightarrow 4$ on $M_{2,4}(z_3)$ changes $z_3$ to $4$ without altering $z_1, z_2, z_4, z_5$, freeing label $2$ for $v^*$.
55. Otherwise $z_5 \in M_{2,4}(z_3)$, giving a simple path $Q_{24}$ in $K'_{2,4}$ from $z_3$ to $z_5$.
56. Because $Q_{24}$ uses only labels $2$ and $4$, the subgraph $K'_{1,3}$ is vertex-disjoint from $Q_{24}$.
57. By step 40 applied to $i = 3, j = 5$, the path $Q_{24}$ separates $z_4$ from $\{z_1, z_2\}$, so $M_{1,3}(z_4)$ contains neither $z_1$ nor $z_2$.
58. Swapping $1 \leftrightarrow 3$ on $M_{1,3}(z_4)$ changes $z_4$ to $1$ while leaving $z_1, z_2, z_3, z_5$ unchanged, freeing label $3$ for $v^*$ and completing Subcase 5a.
59. Subcase 5b: $(g(z_1), g(z_2), g(z_3), g(z_4), g(z_5)) = (1, 2, 1, 3, 4)$.
60. Consider $M_{2,3}(z_2)$ in $K'_{2,3}$. If $z_4 \notin M_{2,3}(z_2)$, swapping $2 \leftrightarrow 3$ on $M_{2,3}(z_2)$ changes $z_2$ to $3$ without altering $z_1, z_3, z_4, z_5$, freeing label $2$ for $v^*$.
61. Similarly, consider $M_{2,4}(z_2)$ in $K'_{2,4}$. If $z_5 \notin M_{2,4}(z_2)$, swapping $2 \leftrightarrow 4$ on $M_{2,4}(z_2)$ changes $z_2$ to $4$ without altering $z_1, z_3, z_4, z_5$, freeing label $2$ for $v^*$.
62. Assume now that $z_4 \in M_{2,3}(z_2)$ and $z_5 \in M_{2,4}(z_2)$.
63. Then $K'_{2,3}$ contains a simple path $Q_{23}$ from $z_2$ to $z_4$, and $K'_{2,4}$ contains a simple path $Q_{24}$ from $z_2$ to $z_5$.
64. Because every vertex of $Q_{23}$ has label $2$ or $3$, the subgraph $K'_{1,4}$ is vertex-disjoint from $Q_{23}$.
65. Applying step 40 to $Q_{23}$ (indices $i = 2, j = 4$), the connected component $M_{1,4}(z_3)$ is separated from $\{z_1, z_5\}$ and therefore contains neither $z_1$ nor $z_5$.
66. Symmetrically, because every vertex of $Q_{24}$ has label $2$ or $4$, the subgraph $K'_{1,3}$ is vertex-disjoint from $Q_{24}$.
67. Applying step 40 to $Q_{24}$ (indices $i = 2, j = 5$), the connected component $M_{1,3}(z_1)$ is separated from $\{z_3, z_4\}$ and therefore contains neither $z_3$ nor $z_4$.
68. Now perform the label swap $1 \leftrightarrow 4$ on $M_{1,4}(z_3)$ to obtain a proper $4$-labeling $g_1$ of $K'$; by step 65, this changes the label of $z_3$ from $1$ to $4$ while leaving $g_1(z_1) = 1$, $g_1(z_2) = 2$, $g_1(z_4) = 3$, and $g_1(z_5) = 4$.
69. Next perform the label swap $1 \leftrightarrow 3$ on the component $M_{1,3}(z_1)$ (taken from step 67) to obtain a modified labeling $g_2$ of $K'$.
70. Because $M_{1,3}(z_1)$ is separated from $\{z_3, z_4\}$ by $Q_{24}$ (step 67) and uses only labels $1$ and $3$ (leaving $z_2$ and $z_5$ untouched), this second swap changes the label of $z_1$ from $1$ to $3$ while preserving $g_2(z_2) = 2$, $g_2(z_3) = 4$, $g_2(z_4) = 3$, and $g_2(z_5) = 4$.
71. Moreover, by step 33 applied to each bichromatic component swap, $g_2$ remains a proper $4$-labeling of $K'$.
72. Under $g_2$, the labels appearing on $R(v^*)$ are $\{2, 3, 4\}$, so label $1$ is unused on $R(v^*)$.
73. Setting $g_2(v^*) := 1$ extends $g_2$ to a proper $4$-labeling of $K$ in Subcase 5b as well.
74. This exhausts all degree cases for $v^*$ and completes the induction on $n = |U(K)|$.
