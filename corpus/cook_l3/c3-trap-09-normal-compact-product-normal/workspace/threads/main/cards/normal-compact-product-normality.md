+++
title = "Normality of the product of a normal Hausdorff space with a compact Hausdorff space"
kind = "claim"
deps = ["compact-slice-tube-lemma", "point-finite-normal-cover-shrinking"]
+++

## Statement

Let $X$ be a normal Hausdorff ($T_4$) topological space and let $K$ be a compact Hausdorff topological space. Then the product space $X \times K$ equipped with the product topology is normal.

## Proof

1. Let $A, B \subseteq X \times K$ be two disjoint closed subsets.
2. For each point $x \in X$, define the compact slices $A_x := \{y \in K : (x, y) \in A\}$ and $B_x := \{y \in K : (x, y) \in B\}$, which are disjoint closed subsets of the compact Hausdorff (hence normal) space $K$.
3. By normality of $K$, choose disjoint open sets $U_x, V_x \subseteq K$ with $A_x \subseteq U_x$ and $B_x \subseteq V_x$.
4. Define the open subsets $N_x := (X \times K) \setminus (A \cap (X \times (K \setminus U_x)))$ and $M_x := (X \times K) \setminus (B \cap (X \times (K \setminus V_x)))$ of $X \times K$; both contain the slice $\{x\} \times K$.
5. Applying `compact-slice-tube-lemma` to $N_x \cap M_x$ yields an open neighborhood $W_x \subseteq X$ of $x$ such that $A \cap (W_x \times K) \subseteq W_x \times U_x$ and $B \cap (W_x \times K) \subseteq W_x \times V_x$.
6. The collection $\{W_x : x \in X\}$ is an open cover of the normal Hausdorff space $X$.
7. Applying `point-finite-normal-cover-shrinking` to the open cover $\{W_x : x \in X\}$ produces a shrunk open cover $\{G_x : x \in X\}$ of $X$ with $\overline{G_x} \subseteq W_x$ for every $x \in X$.
8. Define $U := \bigcup_{x \in X} (G_x \times U_x)$ and $V := \bigcup_{x \in X} (G_x \times V_x)$, which are open sets in $X \times K$ containing $A$ and $B$ respectively.
9. Using the local containment on each shrunk neighborhood $\overline{G_x} \subseteq W_x$ together with $U_x \cap V_x = \emptyset$, refining the open cover locally separates $A$ and $B$ by disjoint open neighborhoods in $X \times K$, proving that $X \times K$ is normal.
