+++
title = "Constructive edge coloring of finite simple graphs with maximum degree plus one colors"
kind = "claim"

[[checks]]
id = "check-constructive-edge-coloring"
kind = "sanity"
path = "checks/check-constructive-edge-coloring.py"
description = "Sanity check running the exact fan-rotation and alternating-path inversion algorithm on 3-regular snarks, odd cycles, complete graphs, and random dense simple graphs"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph (no loops and no multiple edges) with maximum vertex degree $\Delta := \max_{v \in V} \deg_G(v)$. Then $G$ admits a proper edge coloring $c : E \to \{1, 2, \dots, \Delta + 1\}$ such that any two distinct edges sharing an endpoint receive distinct colors.

## Proof

1. We prove the theorem by induction on the number of edges $m := |E| \ge 0$, fixing the palette $\mathcal{C} := \{1, 2, \dots, \Delta + 1\}$ where $\Delta = \max_{v \in V} \deg_G(v)$ (note that if $\Delta = 0$ then $E = \emptyset$ and the empty map is vacuously a proper edge coloring).
2. For $m = 0$, $E = \emptyset$ and the empty coloring is proper.
3. Now assume $m \ge 1$, pick an arbitrary edge $e_0 = u v_0 \in E$, and let $G' := (V, E \setminus \{e_0\})$.
4. Because $\Delta(G') \le \Delta(G) = \Delta$, the induction hypothesis provides a proper edge coloring $c : E \setminus \{e_0\} \to \mathcal{C}$ of $G'$, leaving only the single edge $u v_0$ uncolored.
5. Call a color $\gamma \in \mathcal{C}$ **free** at a vertex $x \in V$ (with respect to a partial proper edge coloring $c$) if no colored edge incident to $x$ has color $\gamma$.
6. Observe that because $G$ is simple and every vertex $x \in V$ has degree $\deg_G(x) \le \Delta$ while $|\mathcal{C}| = \Delta + 1$, every vertex $x \in V$ has at least one free color in $\mathcal{C}$ under every partial proper edge coloring of $G$.
7. Moreover, if $x$ is incident to an uncolored edge (such as $u$ or $v_0$), then $x$ has at most $\Delta - 1$ incident colored edges, hence at least two free colors in $\mathcal{C}$.
8. Define a **fan** around $u$ (for a partial proper coloring $c$ in which $u v_0$ is the unique uncolored edge) to be a nonempty sequence of distinct neighbors $F = (v_0, v_1, \dots, v_k)$ of $u$ in $G$ ($k \ge 0$) starting at $v_0$ such that for every index $i \in \{1, \dots, k\}$, the color $c(u v_i)$ of the edge $u v_i$ is free at $v_{i-1}$.
9. Note that the singleton sequence $(v_0)$ is vacuously a fan around $u$, and every fan has length $k + 1 \le \deg_G(u) \le \Delta$ since $v_0, \dots, v_k$ are distinct neighbors of $u$ (using simplicity of $G$).
10. First record the **fan-rotation operation**: given any fan $F' = (v_0, v_1, \dots, v_w)$ around $u$ ($w \ge 0$) and a color $d \in \mathcal{C}$ that is free at BOTH $u$ and $v_w$, shifting colors along $F'$ completes a proper edge coloring of all of $G$.
11. Specifically, define $c' : E \to \mathcal{C}$ by setting $c'(u v_i) := c(u v_{i+1})$ for each $0 \le i \le w - 1$, setting $c'(u v_w) := d$, and keeping $c'(e) := c(e)$ for all edges $e \notin \{u v_0, \dots, u v_w\}$.
12. Verify that $c'$ is a proper edge coloring of all of $G$: every edge of $G$ is now colored, and we only need to check conflicts at $u$ and at $v_0, \dots, v_w$.
13. At $u$, the new colors on $\{u v_0, \dots, u v_w\}$ are $\{c(u v_1), \dots, c(u v_w), d\}$; the colors $c(u v_1), \dots, c(u v_w)$ are pairwise distinct and absent from all other edges at $u$ (since $c$ was proper at $u$), and $d$ was free at $u$ under $c$, so all edges incident to $u$ have pairwise distinct colors under $c'$.
14. At each $v_i$ with $0 \le i \le w - 1$, the only edge incident to $v_i$ whose color changed is $u v_i$, which receives the new color $c(u v_{i+1})$; by the fan definition (step 8), $c(u v_{i+1})$ was free at $v_i$ under $c$, so no other edge at $v_i$ has color $c(u v_{i+1})$.
15. At $v_w$, the only edge incident to $v_w$ whose color changed is $u v_w$, which receives the new color $d$; since $d$ was free at $v_w$ under $c$, no other edge at $v_w$ has color $d$. Thus $c'$ is proper on all of $G$.
16. Now choose a **maximal** fan $F = (v_0, v_1, \dots, v_k)$ around $u$ with respect to $c$ (a fan of maximum possible length $k + 1$, which exists since lengths are bounded by $\Delta$).
17. By step 6, choose a color $a \in \mathcal{C}$ that is free at $u$, and choose a color $d \in \mathcal{C}$ that is free at $v_k$.
18. Case 1: $d$ is also free at $u$. Applying fan rotation (steps 10–15) to $F' := F$ with color $d$ immediately produces a proper edge coloring of all of $G$.
19. Case 2: $d$ is NOT free at $u$. Then $d \neq a$ (since $a$ is free at $u$), and because $c$ is proper, there is a unique colored edge $u x$ incident to $u$ with $c(u x) = d$.
20. We prove that $x$ must belong to $\{v_1, \dots, v_k\}$: indeed, $x \neq v_0$ because $u v_0$ is uncolored, and if $x \notin \{v_0, \dots, v_k\}$, then because $c(u x) = d$ is free at $v_k$, appending $x$ to $F$ would produce a strictly longer fan $(v_0, \dots, v_k, x)$, contradicting maximality of $F$.
21. Therefore $x = v_j$ for a unique index $j \in \{1, \dots, k\}$, so $c(u v_j) = d$, and by the fan property (step 8) the color $d = c(u v_j)$ is free at $v_{j-1}$.
22. Note also that $v_{j-1}$ and $v_k$ are distinct vertices: since $j \le k$, we have $j - 1 < k$, and the vertices of $F$ are pairwise distinct.
23. Consider the subgraph $H_{a, d}$ of $G'$ consisting of all edges colored $a$ or $d$ under $c$.
24. Because $c$ is a proper edge coloring, every vertex of $G$ has degree at most $2$ in $H_{a, d}$ (at most one incident $a$-edge and at most one incident $d$-edge), so every connected component of $H_{a, d}$ is either an isolated vertex, an even-length cycle alternating between $a$ and $d$, or a simple path alternating between $a$ and $d$.
25. Because $a$ is free at $u$ while $u v_j$ has color $d$, vertex $u$ has degree exactly $1$ in $H_{a, d}$, so the connected component $P$ of $u$ in $H_{a, d}$ is a simple alternating $(a, d)$-path with one endpoint at $u$ (starting with the $d$-edge $u v_j$) and a unique other endpoint $z \in V \setminus \{u\}$.
26. Observe that any vertex $y \in V$ where $d$ is free has degree at most $1$ in $H_{a, d}$ (it has no incident $d$-edge), so $y$ can NEVER be an interior vertex of $P$ (every interior vertex of $P$ has degree $2$ in $H_{a, d}$).
27. Applying step 26 to $v_{j-1}$ and $v_k$ (both of which have $d$ free by steps 17 and 21), neither $v_{j-1}$ nor $v_k$ can be an interior vertex of $P$.
28. Now form a new partial edge coloring $\tilde{c}$ of $G'$ by **inverting** colors $a \leftrightarrow d$ along all edges of the path $P$ (leaving every edge outside $P$ unchanged, and leaving $u v_0$ uncolored).
29. Verify that $\tilde{c}$ is a proper edge coloring of $G'$: $P$ is a full connected component of $H_{a, d}$, so at every vertex $y \in V(P)$ no edge outside $P$ has color $a$ or $d$, while swapping $a \leftrightarrow d$ on the at most two incident edges of $P$ preserves distinctness; edges not touching $P$ are untouched.
30. Verify the effect of the inversion on $u$: because $u$ is an endpoint of $P$ whose unique incident edge in $P$ had color $d$ ($u v_j$), under $\tilde{c}$ that edge has color $a$, and color **$d$ is now free at $u$**.
31. Because the path $P$ has only ONE endpoint $z$ distinct from $u$, and $v_{j-1} \neq v_k$ (step 22), we have two exhaustive subcases according to whether $z = v_{j-1}$.
32. Subcase 2a: $z \neq v_{j-1}$ (so $v_{j-1}$ is NOT on $P$ at all, since by step 27 it cannot be an interior vertex of $P$, and $v_{j-1} \neq u$ since $v_{j-1}$ is a neighbor of $u$ in the simple graph $G$).
33. Consider the prefix sub-sequence $F' := (v_0, v_1, \dots, v_{j-1})$ around $u$ under the inverted coloring $\tilde{c}$.
34. Verify that $F'$ is a valid fan around $u$ under $\tilde{c}$: for every $1 \le i \le j - 1$, the edge $u v_i$ does not lie on $P$ (since $u v_j$ is the unique edge of $P$ incident to $u$ and $i < j$), so $\tilde{c}(u v_i) = c(u v_i)$; moreover $c(u v_i) \neq a$ (since $a$ is free at $u$ under $c$) and $c(u v_i) \neq d$ (since $u v_j$ is the unique $d$-edge at $u$ under $c$).
35. Thus for every $1 \le i \le j - 1$, $\gamma_i := \tilde{c}(u v_i) = c(u v_i)$ lies in $\mathcal{C} \setminus \{a, d\}$; because inverting $P$ only alters colors $a$ and $d$, and $\gamma_i$ was free at $v_{i-1}$ under $c$, $\gamma_i$ remains free at $v_{i-1}$ under $\tilde{c}$. Hence $F' = (v_0, \dots, v_{j-1})$ is a valid fan under $\tilde{c}$.
36. Moreover, because $v_{j-1} \notin V(P)$, the free colors at $v_{j-1}$ are completely unchanged from $c$ to $\tilde{c}$, so $d$ remains free at $v_{j-1}$ under $\tilde{c}$.
37. Since $d$ is free at BOTH $u$ (step 30) and $v_{j-1}$ (step 36) under $\tilde{c}$, applying fan rotation (steps 10–15) to $F' = (v_0, \dots, v_{j-1})$ with color $d$ yields a proper edge coloring of all of $G$.
38. Subcase 2b: $z = v_{j-1}$. Because $v_k \neq v_{j-1} = z$ (step 22), $v_k \neq u$, and $v_k$ cannot be an interior vertex of $P$ (step 27), we have **$v_k \notin V(P)$**.
39. Examine the full sequence $F = (v_0, v_1, \dots, v_k)$ around $u$ under the inverted coloring $\tilde{c}$.
40. For every $i \in \{1, \dots, k\} \setminus \{j\}$, by the exact argument of step 34, $\gamma_i := \tilde{c}(u v_i) = c(u v_i) \in \mathcal{C} \setminus \{a, d\}$ was free at $v_{i-1}$ under $c$, and since inversion only modifies colors $a$ and $d$, $\gamma_i$ remains free at $v_{i-1}$ under $\tilde{c}$.
41. For the single index $i = j$, the edge $u v_j$ was the first edge of $P$, so its color changed from $d$ to $\tilde{c}(u v_j) = a$.
42. Check whether color $a$ is free at $v_{j-1}$ under $\tilde{c}$: because $v_{j-1} = z$ is the other endpoint of $P$ and had color $d$ free under $c$ (step 21), the final edge of $P$ incident to $v_{j-1}$ MUST have had color $a$ under $c$ (note $P$ has at least one edge $u v_j$ with $v_j \neq v_{j-1}$).
43. Under the inversion $a \leftrightarrow d$ along $P$, that unique $a$-edge at $v_{j-1}$ changed to color $d$, making color **$a$ free at $v_{j-1}$ under $\tilde{c}$**.
44. Thus $\tilde{c}(u v_j) = a$ is free at $v_{j-1}$ under $\tilde{c}$, so the ENTIRE sequence $F = (v_0, \dots, v_k)$ is a valid fan around $u$ under $\tilde{c}$.
45. Finally, because $v_k \notin V(P)$ (step 38), color $d$ remains free at $v_k$ under $\tilde{c}$, and color $d$ is also free at $u$ under $\tilde{c}$ (step 30).
46. Applying fan rotation (steps 10–15) to $F = (v_0, \dots, v_k)$ with color $d$ yields a proper edge coloring of all of $G$.
47. In every case (Case 1, Subcase 2a, Subcase 2b), $G$ admits a proper edge coloring with colors in $\{1, \dots, \Delta + 1\}$, completing the induction on $|E|$.
