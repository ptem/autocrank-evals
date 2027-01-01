+++
title = "Separation of a point from a disjoint closed set in a compact Hausdorff space"
kind = "claim"
+++

## Statement

Let $C$ be a compact Hausdorff topological space, let $F \subseteq C$ be a closed subset, and let $x \in C \setminus F$. Then there exist disjoint open subsets $A, B \subseteq C$ such that $x \in A$ and $F \subseteq B$.

## Proof

1. If $F = \emptyset$, take $A := C$ and $B := \emptyset$; assume henceforth that $F \neq \emptyset$.
2. Because $C$ is Hausdorff, for each point $y \in F$ choose disjoint open sets $A_y, B_y \subseteq C$ with $x \in A_y$ and $y \in B_y$.
3. Because $F$ is a closed subset of the compact space $C$, $F$ is compact, so the open cover $\{B_y : y \in F\}$ of $F$ admits a finite subcover $B_{y_1}, \dots, B_{y_r}$ ($r \ge 1$).
4. Set $A := \bigcap_{j=1}^r A_{y_j}$ and $B := \bigcup_{j=1}^r B_{y_j}$; both are open in $C$, $x \in A$, $F \subseteq B$, and $A \cap B = \emptyset$.
