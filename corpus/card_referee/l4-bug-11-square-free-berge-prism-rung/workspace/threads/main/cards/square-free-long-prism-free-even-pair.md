+++
title = "Existence of even pairs in square-free odd-hole-free graphs without long prisms"
kind = "claim"
deps = ["square-free-flat-prism-def", "long-prism-corner-decomposition", "clique-cutset-even-pair-lifting"]
+++

## Statement

Let $G = (V, E)$ be a finite simple square-free odd-hole-free graph that contains no long prism (no prism whose three rungs all have length at least $2$). Then either $G$ is a complete graph or $G$ contains an even pair.

## Proof

1. We prove the statement by strong induction on the number of vertices $n := |V(G)| \ge 1$.
2. For $n = 1$ or $n = 2$: if $G$ is complete, the conclusion holds immediately; if $n = 2$ and $G$ has no edge, the two vertices form an even pair (there are no paths between them, so vacuously every induced path has even length).
3. Fix $n \ge 3$ and assume inductively that every square-free odd-hole-free graph on strictly fewer than $n$ vertices containing no long prism is either complete or contains an even pair.
4. Let $G$ be a square-free odd-hole-free graph on $n$ vertices containing no long prism.
5. If $G$ is disconnected, choose two vertices $u$ and $v$ in distinct connected components of $G$; then $u$ and $v$ are non-adjacent and have no paths between them, so $\{u, v\}$ is vacuously an even pair in $G$.
6. Assume therefore that $G$ is connected and not complete.
7. First suppose that $G$ admits a clique cutset $K \subset V(G)$, with $V(G) = V_1 \cup V_2$, $V_1 \cap V_2 = K$ (a clique), $V_1 \setminus K \neq \emptyset$, $V_2 \setminus K \neq \emptyset$, and no edges between $V_1 \setminus K$ and $V_2 \setminus K$.
8. Examine the induced subgraphs $G_1 := G[V_1]$ and $G_2 := G[V_2]$.
9. Because being square-free, odd-hole-free, and free of long prisms are all hereditary properties (preserved under taking induced subgraphs), both $G_1$ and $G_2$ are square-free odd-hole-free graphs without long prisms.
10. Moreover, $|V_1| = n - |V_2 \setminus K| < n$ and $|V_2| = n - |V_1 \setminus K| < n$.
11. If $G_1$ is not complete, then by the induction hypothesis $G_1$ contains an even pair $\{u, v\}$; applying `clique-cutset-even-pair-lifting` lifts $\{u, v\}$ to an even pair of $G$.
12. Symmetrically, if $G_2$ is not complete, the induction hypothesis gives an even pair in $G_2$, which lifts by `clique-cutset-even-pair-lifting` to an even pair of $G$.
13. Suppose instead that BOTH $G_1 = G[V_1]$ and $G_2 = G[V_2]$ are complete graphs.
14. Choose any vertex $u \in V_1 \setminus K$ and any vertex $v \in V_2 \setminus K$.
15. Because there are no edges between $V_1 \setminus K$ and $V_2 \setminus K$, $u$ and $v$ are non-adjacent in $G$.
16. Take any induced path $P = (x_0, x_1, \dots, x_\ell)$ in $G$ from $x_0 = u$ to $x_\ell = v$.
17. Because $K$ separates $V_1 \setminus K$ from $V_2 \setminus K$, $P$ must contain at least one vertex $x_r \in K$ ($1 \le r \le \ell - 1$).
18. Since $G[V_1]$ is complete and $u, x_r \in V_1$, the edge $u x_r$ exists in $G$; since $P$ is induced, $r = 1$.
19. Similarly, since $G[V_2]$ is complete and $x_r, v \in V_2$, the edge $x_r v$ exists in $G$; since $P$ is induced, $\ell = r + 1 = 2$.
20. Hence every induced path between $u$ and $v$ has length $2$ (which is even), proving that $\{u, v\}$ is an even pair in $G$ and finishing the clique-cutset case.
21. Assume now that $G$ is connected, not complete, and has no clique cutset.
22. Because $G$ is a square-free odd-hole-free graph containing no long prism, apply `long-prism-corner-decomposition` to $G$.
23. Outcomes (1) ($G$ complete) and (3) ($G$ has a clique cutset) are excluded by step 21.
24. Therefore outcome (2) of `long-prism-corner-decomposition` must hold, yielding an even pair in $G$.
25. This completes the induction on $n = |V(G)|$.
