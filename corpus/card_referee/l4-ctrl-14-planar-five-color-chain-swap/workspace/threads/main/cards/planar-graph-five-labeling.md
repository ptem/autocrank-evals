+++
title = "Proper five-labeling of finite simple planar graphs"
kind = "claim"
+++

## Statement

Every finite simple planar graph $G = (V, E)$ admits a proper vertex labeling $c : V(G) \to \{1, 2, 3, 4, 5\}$ such that $c(u) \neq c(v)$ for every edge $uv \in E(G)$.

## Proof

1. We proceed by induction on the number of vertices $n := |V(G)| \ge 1$.
2. For every graph $G$ with $n \le 5$ vertices, assigning distinct labels from $\{1, \dots, 5\}$ to all vertices produces a proper vertex labeling with no monochromatic edges, establishing the base cases.
3. Now assume $n > 5$ and that every finite simple planar graph with strictly fewer than $n$ vertices admits a proper vertex labeling using $\{1, \dots, 5\}$.
4. First we establish the edge bound $e \le 3n - 6$ for every finite simple planar graph with $n \ge 3$ vertices and $e := |E(G)|$ edges.
5. By adding edges inside non-triangular faces without creating loops or parallel edges (or by proving the bound for connected components separately), we may first verify the topological relation $n - e + f = 2$ for every connected planar drawing of a finite simple graph with $f$ faces.
6. Fix a connected planar drawing of a finite simple graph $H$ with $v \ge 1$ vertices, $e_H$ edges, and $f_H$ faces, and induct on $e_H - (v - 1) \ge 0$.
7. When $e_H = v - 1$, the connected graph $H$ is a tree: it has no cycles, so its complement in $\mathbb{R}^2$ is a single connected unbounded region ($f_H = 1$), giving $v - (v - 1) + 1 = 2$.
8. When $e_H > v - 1$, $H$ contains a simple cycle $C$; choose an edge $e_0$ lying on $C$.
9. Deleting $e_0$ keeps the graph connected (since the rest of $C$ still joins the endpoints of $e_0$) and merges the two distinct faces on opposite sides of $e_0$ (separated by the simple closed curve $C$) into a single face.
10. Thus $H - e_0$ has $v$ vertices, $e_H - 1$ edges, and $f_H - 1$ faces; by the induction hypothesis on $e_H - (v - 1)$, we get $v - (e_H - 1) + (f_H - 1) = 2$, hence $v - e_H + f_H = 2$.
11. If $G$ is disconnected, each connected component has fewer than $n$ vertices, so by the outer induction hypothesis on $n$ every component admits a proper labeling from $\{1, \dots, 5\}$, and combining them gives a proper labeling of $G$.
12. Hence assume without loss of generality that $G$ is connected with $n > 5 \ge 4$, and fix a planar embedding of $G$ in $\mathbb{R}^2$ with $f$ faces, so $n - e + f = 2$.
13. If $G$ contains no cycle, then $G$ is a tree with $e = n - 1 \le 3n - 6$ (since $n \ge 4$).
14. Suppose $G$ contains at least one cycle. Because $G$ is simple (no loops and no parallel edges), every closed facial walk along the boundary of any face $F$ traverses at least $3$ edges, counting any bridge twice (once on each side).
15. Indeed, if a face boundary contained only $1$ or $2$ edge-sides, either an edge would be a loop or two distinct edges would share both endpoints, contradicting simplicity (and a single bridge bounding a face with no other edges would belong to a tree component with $n = 2$, contradicting $n \ge 4$).
16. Summing the boundary length $\ell(F) \ge 3$ over all $f$ faces counts each edge at most twice (exactly twice: once for each of its two sides), yielding $3f \le \sum_F \ell(F) = 2e$.
17. Substituting $f = 2 - n + e$ from step 10 gives $3(2 - n + e) \le 2e$, which simplifies directly to $e \le 3n - 6$.
18. By the handshaking identity, $\sum_{v \in V(G)} \deg_G(v) = 2e \le 6n - 12 < 6n$.
19. Therefore the average degree of $G$ is strictly less than $6$, so $G$ possesses at least one vertex $v^* \in V(G)$ with $\deg_G(v^*) \le 5$.
20. Delete $v^*$ and its incident edges from the planar embedding of $G$ to obtain a finite simple planar graph $G' := G - v^*$ on $n - 1$ vertices with an inherited planar embedding.
21. By the outer induction hypothesis, $G'$ admits a proper vertex labeling $c : V(G') \to \{1, \dots, 5\}$.
22. Let $N(v^*)$ be the set of neighbors of $v^*$ in $G$, so $|N(v^*)| = \deg_G(v^*) \le 5$.
23. If the set of labels $\{c(w) : w \in N(v^*)\}$ has size strictly less than $5$, choose any label $a \in \{1, \dots, 5\} \setminus \{c(w) : w \in N(v^*)\}$ and extend $c$ by setting $c(v^*) := a$; since no neighbor of $v^*$ has label $a$, this yields a proper $5$-labeling of $G$.
24. Thus we may assume that all $5$ labels appear on $N(v^*)$ (in particular, $\deg_G(v^*) \ge 5$).
25. Next we recall the elementary bichromatic-component recoloring operation on $G'$.
26. For any two distinct labels $a, b \in \{1, \dots, 5\}$, let $G'_{a,b}$ denote the induced subgraph of $G'$ on the vertex subset $c^{-1}(\{a, b\}) = \{u \in V(G') : c(u) \in \{a, b\}\}$.
27. For any vertex $w \in c^{-1}(\{a, b\})$, write $H_{a,b}(w)$ for the connected component of $w$ in $G'_{a,b}$.
28. Define a modified labeling $\tilde{c} : V(G') \to \{1, \dots, 5\}$ by swapping $a$ and $b$ on $H_{a,b}(w)$ (setting $\tilde{c}(u) := b$ if $u \in H_{a,b}(w)$ with $c(u) = a$, $\tilde{c}(u) := a$ if $u \in H_{a,b}(w)$ with $c(u) = b$, and $\tilde{c}(u) := c(u)$ for all $u \notin H_{a,b}(w)$).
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
41. By steps 19 and 24, we have both $\deg_G(v^*) \le 5$ and $\deg_G(v^*) \ge 5$, so $\deg_G(v^*) = 5$ and all five labels $\{1, 2, 3, 4, 5\}$ appear on $N(v^*)$.
42. List the five neighbors of $v^*$ in cyclic clockwise order around $v^*$ in the fixed planar embedding as $w_1, w_2, w_3, w_4, w_5$.
43. Because all five labels appear on these five distinct neighbors, each label occurs exactly once; after permuting the palette labels $\{1, 2, 3, 4, 5\}$, we may assume $c(w_m) = m$ for each $m \in \{1, 2, 3, 4, 5\}$.
44. Examine the bichromatic subgraph $G'_{1,3}$ induced by $c^{-1}(\{1, 3\})$ and the connected component $H_{1,3}(w_1)$ containing $w_1$.
45. Case 1: $w_3 \notin H_{1,3}(w_1)$.
46. Define $\tilde{c} : V(G') \to \{1, 2, 3, 4, 5\}$ by swapping labels $1 \leftrightarrow 3$ on the single component $H_{1,3}(w_1)$ and leaving every vertex outside $H_{1,3}(w_1)$ unchanged.
47. By step 33, $\tilde{c}$ is a proper $5$-labeling of $G'$.
48. Check the label of every neighbor of $v^*$ under $\tilde{c}$: since $w_1 \in H_{1,3}(w_1)$ with $c(w_1) = 1$, we have $\tilde{c}(w_1) = 3$.
49. Because $w_3 \notin H_{1,3}(w_1)$, we have $\tilde{c}(w_3) = c(w_3) = 3$.
50. Because $c(w_2) = 2$, $c(w_4) = 4$, and $c(w_5) = 5$ do not lie in $\{1, 3\}$, none of $w_2, w_4, w_5$ belong to $G'_{1,3}$ or to $H_{1,3}(w_1)$, so $\tilde{c}(w_2) = 2$, $\tilde{c}(w_4) = 4$, and $\tilde{c}(w_5) = 5$.
51. Hence the set of labels appearing on $N(v^*)$ under $\tilde{c}$ is $\{2, 3, 4, 5\}$, which omits label $1$.
52. Setting $\tilde{c}(v^*) := 1$ yields a proper $5$-labeling of $G$, completing Case 1.
53. Case 2: $w_3 \in H_{1,3}(w_1)$.
54. Because $H_{1,3}(w_1)$ is a connected subgraph of $G'_{1,3}$ containing both $w_1$ and $w_3$, there exists a simple path $P_{13}$ in $G'_{1,3}$ joining $w_1$ to $w_3$.
55. Every vertex of $P_{13}$ has label $1$ or $3$ under $c$.
56. Now consider the bichromatic subgraph $G'_{2,4}$ induced by $c^{-1}(\{2, 4\})$ and the connected component $H_{2,4}(w_2)$ containing $w_2$.
57. Because every vertex of $G'_{2,4}$ has label $2$ or $4$ under $c$, the subgraphs $P_{13}$ and $G'_{2,4}$ are completely vertex-disjoint.
58. In particular, the connected subgraph $H_{2,4}(w_2)$ of $G'$ is vertex-disjoint from $P_{13}$.
59. In the cyclic clockwise ordering $w_1, w_2, w_3, w_4, w_5$ around $v^*$, the indices $i = 1$ and $j = 3$ satisfy $1 < 2 < 3$ and $4 > 3$.
60. Applying step 40 to $P_{13}$ with $i = 1$ and $j = 3$, the connected subgraph $H_{2,4}(w_2)$ (which contains $w_2$) cannot contain $w_4$ (nor $w_5$).
61. Therefore $w_4 \notin H_{2,4}(w_2)$.
62. Define $\tilde{c} : V(G') \to \{1, 2, 3, 4, 5\}$ by performing the single swap of labels $2 \leftrightarrow 4$ on $H_{2,4}(w_2)$ and leaving all vertices outside $H_{2,4}(w_2)$ unchanged.
63. By step 33, because only a single connected component of $G'_{2,4}$ is swapped under the unmodified labeling $c$, the resulting map $\tilde{c}$ is a proper $5$-labeling of $G'$.
64. Check the label of every neighbor of $v^*$ under $\tilde{c}$: since $w_2 \in H_{2,4}(w_2)$ with $c(w_2) = 2$, we have $\tilde{c}(w_2) = 4$.
65. Because $w_4 \notin H_{2,4}(w_2)$, we have $\tilde{c}(w_4) = c(w_4) = 4$.
66. Because $c(w_1) = 1$, $c(w_3) = 3$, and $c(w_5) = 5$ do not lie in $\{2, 4\}$, none of $w_1, w_3, w_5$ belong to $H_{2,4}(w_2)$, so $\tilde{c}(w_1) = 1$, $\tilde{c}(w_3) = 3$, and $\tilde{c}(w_5) = 5$.
67. Hence the set of labels appearing on $N(v^*)$ under $\tilde{c}$ is $\{1, 3, 4, 5\}$, which omits label $2$.
68. Setting $\tilde{c}(v^*) := 2$ therefore produces no monochromatic edge incident to $v^*$.
69. Since $\tilde{c}$ is proper on $G' = G - v^*$ and $\tilde{c}(v^*) \neq \tilde{c}(w)$ for every $w \in N(v^*)$, $\tilde{c}$ is a proper $5$-labeling of $G$ in Case 2 as well.
70. Combining Case 1 and Case 2 completes the inductive step for $n = |V(G)|$.
71. By mathematical induction, every finite simple planar graph admits a proper $5$-labeling.
