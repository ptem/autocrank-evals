+++
title = "Chromatic number bounded by maximum degree for connected non-complete non-odd-cycle graphs"
kind = "claim"
+++

## Statement

Let $G = (V, E)$ be a finite simple connected graph with maximum degree $\Delta := \Delta(G) = \max_{v \in V} \deg_G(v)$. If $G$ is neither a complete graph nor an odd cycle, then $\chi(G) \le \Delta$.

## Proof

1. Handle $\Delta \le 2$ first: if $\Delta = 0$ then $G = K_1$ is complete; if $\Delta = 1$ then $G = K_2$ is complete; if $\Delta = 2$ then the connected graph $G$ is either a path or a cycle, and excluding odd cycles leaves paths and even cycles, all of which are $2$-colorable ($\chi(G) \le 2 = \Delta$).
2. Assume henceforth that $\Delta \ge 3$ and $G$ is not complete.
3. Next handle the case where $G$ is not $\Delta$-regular: pick a vertex $r \in V$ with $\deg_G(r) < \Delta$, take a breadth-first spanning tree $T$ rooted at $r$, and order $V$ as $v_1, \dots, v_n = r$ by nonincreasing distance from $r$.
4. Coloring greedily in order $v_1, \dots, v_{n-1}$ uses at most $\Delta$ colors because each $v_i$ ($i < n$) has a parent in $T$ appearing later in the ordering, hence at most $\Delta - 1$ earlier neighbors; finally $r$ has $\deg_G(r) \le \Delta - 1$ neighbors, leaving an available color among $\{1, \dots, \Delta\}$.
5. Next handle the case where $G$ is $\Delta$-regular and has a cut-vertex $x$: decompose $G = G_1 \cup G_2$ with $V(G_1) \cap V(G_2) = \{x\}$ and $|V(G_1)|, |V(G_2)| \ge 2$. In each $G_i$, $\deg_{G_i}(x) < \Delta$, so step 4 colors each $G_i$ with $\Delta$ colors; permuting the colors on $G_2$ so $x$ receives the same color in both yields a proper $\Delta$-coloring of $G$.
6. It remains to treat a $2$-connected $\Delta$-regular graph $G \neq K_{\Delta + 1}$ with $\Delta \ge 3$.
7. Note that if there exists a triple of distinct vertices $(u, v, w)$ such that $uv, vw \in E$, $uw \notin E$, and $G - \{u, w\}$ is connected, then taking a spanning tree of $G - \{u, w\}$ rooted at $v$, ordering $V \setminus \{u, w\}$ from leaves to $v$, coloring $u$ and $w$ with color $1$, and greedily coloring $V \setminus \{u, w\}$ leaves at least one color for $v$ (since two neighbors $u, w$ share color $1$, leaving at most $\Delta - 1$ distinct colors in $N(v)$).
8. Because $G$ is not complete and connected, there always exist vertices $u, v, w$ with $uv, vw \in E$ and $uw \notin E$; however, when $G$ is merely $2$-connected rather than $3$-connected, $\{u, w\}$ can be a $2$-vertex cut disconnecting $G - \{u, w\}$, so constructing a triple $(u, v, w)$ with $G - \{u, w\}$ connected remains to be completed.
