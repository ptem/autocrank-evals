+++
title = "Extension of a maximum critical independent set and expansion of the residual subgraph"
kind = "claim"
deps = ["degree-annihilation-critical-def"]
+++

## Statement

Let $G = (V, E)$ be a finite simple graph and let $I_c \subseteq V$ be a critical independent set of maximum cardinality $|I_c| = \alpha'(G)$. Let $H := G - (I_c \cup N_G(I_c))$ be the induced subgraph obtained by deleting $I_c$ and its open neighborhood $N_G(I_c)$.
1. There exists a maximum independent set $I^*$ of $G$ (with $|I^*| = \alpha(G)$) such that $I_c \subseteq I^*$, and consequently $\alpha(H) = \alpha(G) - |I_c|$.
2. Every nonempty independent set $J \subseteq V(H)$ satisfies $|N_H(J)| \ge |J| + 1$.
3. If $V(H)$ is nonempty, then $\alpha(H) < |V(H)| / 2$.

## Proof

1. For part (1), let $I$ be any maximum independent set of $G$ ($|I| = \alpha(G)$), and define $I^* := I_c \cup (I \setminus (I_c \cup N_G(I_c)))$.
2. Because $I_c$ and $I$ are independent and no vertex of $I \setminus (I_c \cup N_G(I_c))$ is adjacent to $I_c$, the set $I^*$ is an independent set of $G$.
3. To compare $|I^*|$ with $|I|$, decompose $I_c$ and $I$ along their intersection $I_c \cap I$ and examine the critical difference of $I_c \cap I$.
4. Specifically, set $A := I_c \setminus I$ and $B := I \cap N_G(I_c)$. Notice that $I^* = (I \setminus B) \cup A$, so $|I^*| = |I| + |A| - |B|$.
5. Every vertex of $B = I \cap N_G(I_c)$ is adjacent to at least one vertex of $I_c$, and since $I$ is independent no vertex of $B$ is adjacent to $I_c \cap I$; hence $B \subseteq N_G(A) \setminus N_G(I_c \cap I)$, which means $N_G(I_c) = N_G(I_c \cap I) \cup (N_G(A) \setminus N_G(I_c \cap I))$ has size $|N_G(I_c)| \ge |N_G(I_c \cap I)| + |B|$.
6. Because $I_c$ is critical and $I_c \cap I$ is an independent set, we have $|I_c| - |N_G(I_c)| \ge |I_c \cap I| - |N_G(I_c \cap I)|$, which rearranges to $|A| = |I_c| - |I_c \cap I| \ge |N_G(I_c)| - |N_G(I_c \cap I)| \ge |B|$.
7. Therefore $|I^*| = |I| + |A| - |B| \ge |I| = \alpha(G)$, so $I^*$ is a maximum independent set of $G$ containing $I_c$.
8. For any independent set $J$ of $H$, $I_c \cup J$ is an independent set of $G$, so $|I_c| + \alpha(H) \le \alpha(G)$; conversely $I^* \setminus I_c$ is an independent set of $H$ of size $\alpha(G) - |I_c|$, proving $\alpha(H) = \alpha(G) - |I_c|$.
9. For part (2), let $J \subseteq V(H)$ be any nonempty independent set of $H$.
10. Because $V(H)$ is disjoint from $I_c \cup N_G(I_c)$, the union $I_c \cup J$ is an independent set of $G$ of cardinality $|I_c| + |J| > |I_c| = \alpha'(G)$, and its open neighborhood in $G$ is $N_G(I_c \cup J) = N_G(I_c) \cup N_H(J)$ (disjoint union, since every neighbor of $J$ outside $N_G(I_c)$ lies in $V(H)$ and no vertex of $J$ is adjacent to $I_c$).
11. Because $|I_c \cup J| > \alpha'(G)$, the set $I_c \cup J$ cannot be critical, so $|I_c \cup J| - |N_G(I_c \cup J)| < d_c(G) = |I_c| - |N_G(I_c)|$.
12. Expanding the left-hand side as $(|I_c| + |J|) - (|N_G(I_c)| + |N_H(J)|)$ and cancelling $|I_c| - |N_G(I_c)|$ gives $|J| - |N_H(J)| < 0$, hence $|N_H(J)| \ge |J| + 1$.
13. For part (3), suppose $V(H) \neq \emptyset$ and let $J^*$ be a maximum independent set of $H$, so $|J^*| = \alpha(H) \ge 1$.
14. Because $J^*$ and $N_H(J^*)$ are disjoint subsets of $V(H)$, part (2) yields $|V(H)| \ge |J^*| + |N_H(J^*)| \ge 2|J^*| + 1 = 2\alpha(H) + 1$, so $\alpha(H) < |V(H)| / 2$.
