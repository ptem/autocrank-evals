+++
title = "Exact minimax formula for the maximum matching size of a finite graph"
kind = "claim"
deps = ["lem-deletion-stability", "lem-factor-critical-components", "lem-bipartite-component-hall", "lem-matching-deficit-upper-bound"]

[[checks]]
id = "check-matching-minimax"
kind = "falsification"
path = "checks/check-matching-minimax.py"
desc = "Verify the exact matching minimax formula against exact DP matchings across non-bipartite and random graphs"
+++

## Statement

For every finite simple graph $G = (V, E)$, the maximum matching size satisfies $\nu(G) = \frac{1}{2} \min_{S \subseteq V} \big(|V| + |S| - o(G - S)\big)$.

## Proof

1. Let $G = (V, E)$ be a finite simple graph with matching number $\nu(G)$.
2. We prove the exact minimax identity $\nu(G) = \frac{1}{2} \min_{S \subseteq V} \big(|V| + |S| - o(G - S)\big)$, where $o(H)$ denotes the number of odd connected components of $H$.
3. First handle the empty graph $V = \emptyset$: then $\nu(G) = 0$ and the minimum over $S = \emptyset$ is $\frac{1}{2}(0 + 0 - 0) = 0$.
4. Assume $V \neq \emptyset$. By `lem-matching-deficit-upper-bound`, for EVERY subset $S \subseteq V$ we have $\nu(G) \le \frac{1}{2}(|V| + |S| - o(G - S))$.
5. Taking the minimum over all $S \subseteq V$ yields the upper bound $\nu(G) \le \frac{1}{2} \min_{S \subseteq V} (|V| + |S| - o(G - S))$.
6. To prove equality, it suffices to exhibit ONE subset $S^* \subseteq V$ and ONE matching $M$ of $G$ whose cardinality satisfies $|M| = \frac{1}{2}(|V| + |S^*| - o(G - S^*))$.
7. Let $(D(G), A(G), C(G))$ be the canonical vertex tripartition of `def-canonical-matching-partition`:
8. Recall that $D(G)$ consists of vertices missed by at least one maximum matching, $A(G) := N_G(D(G)) \setminus D(G)$ is the neighborhood of $D(G)$ outside $D(G)$, and $C(G) := V \setminus (D(G) \cup A(G))$.
9. Set $S^* := A(G) \subseteq V$, and analyze the connected components of $G - A(G)$.
10. By definition of $A(G)$ (step 8), NO edge of $G$ joins any vertex in $D(G)$ to any vertex in $C(G)$.
11. Therefore $G - A(G)$ is the vertex-disjoint union of the two induced subgraphs $G[D(G)]$ and $G[C(G)]$.
12. Let $\mathcal{K} = \{K_1, \dots, K_q\}$ be the set of connected components of $G[D(G)]$, and let $\mathcal{L}$ be the set of connected components of $G[C(G)]$.
13. Apply `lem-factor-critical-components` to $G$: every component $K_i \in \mathcal{K}$ of $G[D(G)]$ is factor-critical (for every $v \in K_i$, $K_i - v$ has a perfect matching).
14. In particular, every component $K_i \in \mathcal{K}$ has ODD cardinality $|V(K_i)| = 2 r_i + 1$ ($r_i \ge 0$) and admits a matching of size $(|V(K_i)| - 1) / 2$ avoiding any prescribed vertex $v \in V(K_i)$.
15. Next examine $G[C(G)]$: we prove that $G[C(G)]$ admits a perfect matching (hence every component $L \in \mathcal{L}$ has even cardinality).
16. List the vertices of $A(G)$ as $a_1, \dots, a_s$ ($s := |A(G)| \ge 0$) and delete them inductively from $G$ using `lem-deletion-stability`.
17. If $s = 0$, then $A(G) = \emptyset$ and $H := G - A(G) = G$ trivially satisfies $D(H) = D(G)$, $A(H) = \emptyset$, and $C(H) = C(G)$.
18. For each $r \in \{1, \dots, s\}$, let $G_r := G - \{a_1, \dots, a_r\}$ (with $G_0 := G$).
19. Assuming inductively $D(G_{r-1}) = D(G)$, $A(G_{r-1}) = \{a_r, \dots, a_s\}$, and $C(G_{r-1}) = C(G)$, we have $a_r \in A(G_{r-1})$.
20. Applying `lem-deletion-stability` to $G_{r-1}$ and $a_r \in A(G_{r-1})$ gives $\nu(G_r) = \nu(G_{r-1}) - 1$, $D(G_r) = D(G_{r-1}) = D(G)$, $A(G_r) = A(G_{r-1}) \setminus \{a_r\} = \{a_{r+1}, \dots, a_s\}$, and $C(G_r) = C(G_{r-1}) = C(G)$.
21. Completing the induction at $r = s$ yields $H := G_s = G - A(G)$ with $D(H) = D(G)$, $A(H) = \emptyset$, and $C(H) = C(G)$.
22. Let $M_H$ be any maximum matching of $H = G[D(G)] \sqcup G[C(G)]$.
23. Because $C(H) = V(H) \setminus D(H)$, every vertex of $C(G)$ is covered by $M_H$; since $G[C(G)]$ has no edges to $G[D(G)]$, the restriction $M_C := M_H \cap E(G[C(G)])$ is a PERFECT matching of $G[C(G)]$.
24. Consequently, $|V(C(G))|$ is even, $|M_C| = |V(C(G))| / 2$, and every component $L \in \mathcal{L}$ of $G[C(G)]$ has even order (contributing $0$ to $o(G - A(G))$).
25. Combining steps 14 and 24 yields the exact odd-component count: $o(G - A(G)) = |\mathcal{K}| = q$.
26. Next construct a matching $M_A$ in $G$ covering EVERY vertex of $A(G)$ into distinct components of $\mathcal{K}$.
27. Form the bipartite graph $B$ with bipartition $(A(G), \mathcal{K})$ where $a \in A(G)$ is adjacent to $K_i \in \mathcal{K}$ iff $a$ has at least one neighbor in $V(K_i)$ in $G$.
28. Apply `lem-bipartite-component-hall` to $B$: for every nonempty $X \subseteq A(G)$, $|N_B(X)| > |X|$ (in particular $|N_B(X)| \ge |X|$ for all $X \subseteq A(G)$).
29. By Hall's matching theorem on the finite bipartite graph $B$, there exists an injection $\phi : A(G) \hookrightarrow \mathcal{K}$ such that each $a \in A(G)$ has a neighbor $v_a \in V(\phi(a))$ in $G$.
30. Let $M_A := \{\{a, v_a\} : a \in A(G)\}$; because the components $\phi(a)$ are pairwise disjoint, $M_A$ is a matching of size $|A(G)|$ covering all of $A(G)$ and exactly one vertex $v_a$ in each matched component $\phi(a) \in \mathcal{K}$.
31. Now fill every component $K_i \in \mathcal{K}$ internally using step 13 (`lem-factor-critical-components`):
32. If $K_i = \phi(a)$ for the unique $a \in A(G)$ matched into $K_i$, choose a perfect matching $M_i$ of $K_i - v_a$, of size $(|V(K_i)| - 1) / 2$.
33. If $K_i \notin \phi(A(G))$ is unmatched from $A(G)$, pick an arbitrary vertex $w_i \in V(K_i)$ and choose a perfect matching $M_i$ of $K_i - w_i$, of size $(|V(K_i)| - 1) / 2$.
34. Observe that the edge sets $M_C$, $M_A$, and $M_1, \dots, M_q$ cover pairwise disjoint vertex sets, so $M := M_C \cup M_A \cup \bigcup_{i=1}^q M_i$ is a valid matching of $G$.
35. Compute the cardinality of $M$ directly:
36. $|M| = |M_C| + |M_A| + \sum_{i=1}^q |M_i| = \frac{|V(C(G))|}{2} + |A(G)| + \sum_{i=1}^q \frac{|V(K_i)| - 1}{2}$.
37. Using $|V(C(G))| + \sum_{i=1}^q |V(K_i)| = |V| - |A(G)|$ and $q = o(G - A(G))$ (step 25):
38. $|M| = \frac{|V| - |A(G)| - q}{2} + |A(G)| = \frac{1}{2}\big(|V| + |A(G)| - o(G - A(G))\big)$.
39. Since $\nu(G) \ge |M|$ and step 4 gives $\nu(G) \le \frac{1}{2}(|V| + |A(G)| - o(G - A(G))) = |M|$, we obtain exact equality:
40. $\nu(G) = \frac{1}{2}\big(|V| + |A(G)| - o(G - A(G))\big) = \frac{1}{2} \min_{S \subseteq V} \big(|V| + |S| - o(G - S)\big)$, completing the proof.
