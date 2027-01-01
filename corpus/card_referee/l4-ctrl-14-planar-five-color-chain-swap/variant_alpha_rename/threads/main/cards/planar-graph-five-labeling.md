+++
title = "Proper five-labeling of finite simple planar graphs"
kind = "claim"
+++

## Statement

Every finite simple planar graph $K = (U, A)$ admits a proper vertex labeling $g : U(K) \to \{1, 2, 3, 4, 5\}$ such that $g(u) \neq g(v)$ for every edge $uv \in A(K)$.

## Proof

1. We proceed by induction on the number of vertices $n := |U(K)| \ge 1$.
2. For every graph $K$ with $n \le 5$ vertices, assigning distinct labels from $\{1, \dots, 5\}$ to all vertices produces a proper vertex labeling with no monochromatic edges, establishing the base cases.
3. Now assume $n > 5$ and that every finite simple planar graph with strictly fewer than $n$ vertices admits a proper vertex labeling using $\{1, \dots, 5\}$.
4. First we establish the edge bound $e \le 3n - 6$ for every finite simple planar graph with $n \ge 3$ vertices and $e := |A(K)|$ edges.
5. By adding edges inside non-triangular faces without creating loops or parallel edges (or by proving the bound for connected components separately), we may first verify the topological relation $n - e + f = 2$ for every connected planar drawing of a finite simple graph with $f$ faces.
6. Fix a connected planar drawing of a finite simple graph $M$ with $v \ge 1$ vertices, $e_M$ edges, and $f_M$ faces, and induct on $e_M - (v - 1) \ge 0$.
7. When $e_M = v - 1$, the connected graph $M$ is a tree: it has no cycles, so its complement in $\mathbb{R}^2$ is a single connected unbounded region ($f_M = 1$), giving $v - (v - 1) + 1 = 2$.
8. When $e_M > v - 1$, $M$ contains a simple cycle $C$; choose an edge $e_0$ lying on $C$.
9. Deleting $e_0$ keeps the graph connected (since the rest of $C$ still joins the endpoints of $e_0$) and merges the two distinct faces on opposite sides of $e_0$ (separated by the simple closed curve $C$) into a single face.
10. Thus $M - e_0$ has $v$ vertices, $e_M - 1$ edges, and $f_M - 1$ faces; by the induction hypothesis on $e_M - (v - 1)$, we get $v - (e_M - 1) + (f_M - 1) = 2$, hence $v - e_M + f_M = 2$.
11. If $K$ is disconnected, each connected component has fewer than $n$ vertices, so by the outer induction hypothesis on $n$ every component admits a proper labeling from $\{1, \dots, 5\}$, and combining them gives a proper labeling of $K$.
12. Hence assume without loss of generality that $K$ is connected with $n > 5 \ge 4$, and fix a planar embedding of $K$ in $\mathbb{R}^2$ with $f$ faces, so $n - e + f = 2$.
13. If $K$ contains no cycle, then $K$ is a tree with $e = n - 1 \le 3n - 6$ (since $n \ge 4$).
14. Suppose $K$ contains at least one cycle. Because $K$ is simple (no loops and no parallel edges), every closed facial walk along the boundary of any face $F$ traverses at least $3$ edges, counting any bridge twice (once on each side).
15. Indeed, if a face boundary contained only $1$ or $2$ edge-sides, either an edge would be a loop or two distinct edges would share both endpoints, contradicting simplicity (and a single bridge bounding a face with no other edges would belong to a tree component with $n = 2$, contradicting $n \ge 4$).
16. Summing the boundary length $\ell(F) \ge 3$ over all $f$ faces counts each edge at most twice (exactly twice: once for each of its two sides), yielding $3f \le \sum_F \ell(F) = 2e$.
17. Substituting $f = 2 - n + e$ from step 10 gives $3(2 - n + e) \le 2e$, which simplifies directly to $e \le 3n - 6$.
18. By the handshaking identity, $\sum_{v \in U(K)} \deg_K(v) = 2e \le 6n - 12 < 6n$.
19. Therefore the average degree of $K$ is strictly less than $6$, so $K$ possesses at least one vertex $v^* \in U(K)$ with $\deg_K(v^*) \le 5$.
20. Delete $v^*$ and its incident edges from the planar embedding of $K$ to obtain a finite simple planar graph $K' := K - v^*$ on $n - 1$ vertices with an inherited planar embedding.
21. By the outer induction hypothesis, $K'$ admits a proper vertex labeling $g : U(K') \to \{1, \dots, 5\}$.
22. Let $R(v^*)$ be the set of neighbors of $v^*$ in $K$, so $|R(v^*)| = \deg_K(v^*) \le 5$.
23. If the set of labels $\{g(z) : z \in R(v^*)\}$ has size strictly less than $5$, choose any label $r \in \{1, \dots, 5\} \setminus \{g(z) : z \in R(v^*)\}$ and extend $g$ by setting $g(v^*) := r$; since no neighbor of $v^*$ has label $r$, this yields a proper $5$-labeling of $K$.
24. Thus we may assume that all $5$ labels appear on $R(v^*)$ (in particular, $\deg_K(v^*) \ge 5$).
25. Next we recall the elementary bichromatic-component recoloring operation on $K'$.
26. For any two distinct labels $r, s \in \{1, \dots, 5\}$, let $K'_{r,s}$ denote the induced subgraph of $K'$ on the vertex subset $g^{-1}(\{r, s\}) = \{u \in U(K') : g(u) \in \{r, s\}\}$.
27. For any vertex $z \in g^{-1}(\{r, s\})$, write $M_{r,s}(z)$ for the connected component of $z$ in $K'_{r,s}$.
28. Define a modified labeling $\tilde{g} : U(K') \to \{1, \dots, 5\}$ by swapping $r$ and $s$ on $M_{r,s}(z)$ (setting $\tilde{g}(u) := s$ if $u \in M_{r,s}(z)$ with $g(u) = r$, $\tilde{g}(u) := r$ if $u \in M_{r,s}(z)$ with $g(u) = s$, and $\tilde{g}(u) := g(u)$ for all $u \notin M_{r,s}(z)$).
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
41. By steps 19 and 24, we have both $\deg_K(v^*) \le 5$ and $\deg_K(v^*) \ge 5$, so $\deg_K(v^*) = 5$ and all five labels $\{1, 2, 3, 4, 5\}$ appear on $R(v^*)$.
42. List the five neighbors of $v^*$ in cyclic clockwise order around $v^*$ in the fixed planar embedding as $z_1, z_2, z_3, z_4, z_5$.
43. Because all five labels appear on these five distinct neighbors, each label occurs exactly once; after permuting the palette labels $\{1, 2, 3, 4, 5\}$, we may assume $g(z_m) = m$ for each $m \in \{1, 2, 3, 4, 5\}$.
44. Examine the bichromatic subgraph $K'_{1,3}$ induced by $g^{-1}(\{1, 3\})$ and the connected component $M_{1,3}(z_1)$ containing $z_1$.
45. Case 1: $z_3 \notin M_{1,3}(z_1)$.
46. Define $\tilde{g} : U(K') \to \{1, 2, 3, 4, 5\}$ by swapping labels $1 \leftrightarrow 3$ on the single component $M_{1,3}(z_1)$ and leaving every vertex outside $M_{1,3}(z_1)$ unchanged.
47. By step 33, $\tilde{g}$ is a proper $5$-labeling of $K'$.
48. Check the label of every neighbor of $v^*$ under $\tilde{g}$: since $z_1 \in M_{1,3}(z_1)$ with $g(z_1) = 1$, we have $\tilde{g}(z_1) = 3$.
49. Because $z_3 \notin M_{1,3}(z_1)$, we have $\tilde{g}(z_3) = g(z_3) = 3$.
50. Because $g(z_2) = 2$, $g(z_4) = 4$, and $g(z_5) = 5$ do not lie in $\{1, 3\}$, none of $z_2, z_4, z_5$ belong to $K'_{1,3}$ or to $M_{1,3}(z_1)$, so $\tilde{g}(z_2) = 2$, $\tilde{g}(z_4) = 4$, and $\tilde{g}(z_5) = 5$.
51. Hence the set of labels appearing on $R(v^*)$ under $\tilde{g}$ is $\{2, 3, 4, 5\}$, which omits label $1$.
52. Setting $\tilde{g}(v^*) := 1$ yields a proper $5$-labeling of $K$, completing Case 1.
53. Case 2: $z_3 \in M_{1,3}(z_1)$.
54. Because $M_{1,3}(z_1)$ is a connected subgraph of $K'_{1,3}$ containing both $z_1$ and $z_3$, there exists a simple path $Q_{13}$ in $K'_{1,3}$ joining $z_1$ to $z_3$.
55. Every vertex of $Q_{13}$ has label $1$ or $3$ under $g$.
56. Now consider the bichromatic subgraph $K'_{2,4}$ induced by $g^{-1}(\{2, 4\})$ and the connected component $M_{2,4}(z_2)$ containing $z_2$.
57. Because every vertex of $K'_{2,4}$ has label $2$ or $4$ under $g$, the subgraphs $Q_{13}$ and $K'_{2,4}$ are completely vertex-disjoint.
58. In particular, the connected subgraph $M_{2,4}(z_2)$ of $K'$ is vertex-disjoint from $Q_{13}$.
59. In the cyclic clockwise ordering $z_1, z_2, z_3, z_4, z_5$ around $v^*$, the indices $i = 1$ and $j = 3$ satisfy $1 < 2 < 3$ and $4 > 3$.
60. Applying step 40 to $Q_{13}$ with $i = 1$ and $j = 3$, the connected subgraph $M_{2,4}(z_2)$ (which contains $z_2$) cannot contain $z_4$ (nor $z_5$).
61. Therefore $z_4 \notin M_{2,4}(z_2)$.
62. Define $\tilde{g} : U(K') \to \{1, 2, 3, 4, 5\}$ by performing the single swap of labels $2 \leftrightarrow 4$ on $M_{2,4}(z_2)$ and leaving all vertices outside $M_{2,4}(z_2)$ unchanged.
63. By step 33, because only a single connected component of $K'_{2,4}$ is swapped under the unmodified labeling $g$, the resulting map $\tilde{g}$ is a proper $5$-labeling of $K'$.
64. Check the label of every neighbor of $v^*$ under $\tilde{g}$: since $z_2 \in M_{2,4}(z_2)$ with $g(z_2) = 2$, we have $\tilde{g}(z_2) = 4$.
65. Because $z_4 \notin M_{2,4}(z_2)$, we have $\tilde{g}(z_4) = g(z_4) = 4$.
66. Because $g(z_1) = 1$, $g(z_3) = 3$, and $g(z_5) = 5$ do not lie in $\{2, 4\}$, none of $z_1, z_3, z_5$ belong to $M_{2,4}(z_2)$, so $\tilde{g}(z_1) = 1$, $\tilde{g}(z_3) = 3$, and $\tilde{g}(z_5) = 5$.
67. Hence the set of labels appearing on $R(v^*)$ under $\tilde{g}$ is $\{1, 3, 4, 5\}$, which omits label $2$.
68. Setting $\tilde{g}(v^*) := 2$ therefore produces no monochromatic edge incident to $v^*$.
69. Since $\tilde{g}$ is proper on $K' = K - v^*$ and $\tilde{g}(v^*) \neq \tilde{g}(z)$ for every $z \in R(v^*)$, $\tilde{g}$ is a proper $5$-labeling of $K$ in Case 2 as well.
70. Combining Case 1 and Case 2 completes the inductive step for $n = |U(K)|$.
71. By mathematical induction, every finite simple planar graph admits a proper $5$-labeling.
