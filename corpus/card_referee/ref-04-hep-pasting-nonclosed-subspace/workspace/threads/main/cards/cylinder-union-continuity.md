+++
title = "Continuity of maps defined piecewise on the union of a base and a subcylinder"
kind = "claim"
+++

## Statement

Let $X$ and $Y$ be topological spaces, let $I = [0, 1]$, and let $A \subseteq X$ be an arbitrary subspace.
Equip $Z = (X \times \{0\}) \cup (A \times I)$ with the subspace topology inherited from $X \times I$.
Then a map $F : Z \to Y$ is continuous if and only if its restrictions $F|_{X \times \{0\}}$ and $F|_{A \times I}$ are both continuous.

## Proof

If $F : Z \to Y$ is continuous, then its restrictions to the subspaces $X \times \{0\}$ and $A \times I$ are continuous.
Conversely, suppose $F|_{X \times \{0\}}$ and $F|_{A \times I}$ are continuous, and let $C \subseteq Y$ be any closed subset.
Then $F^{-1}(C) = (F|_{X \times \{0\}})^{-1}(C) \cup (F|_{A \times I})^{-1}(C)$.
By continuity of the two restrictions, $(F|_{X \times \{0\}})^{-1}(C)$ is closed in $X \times \{0\}$ and $(F|_{A \times I})^{-1}(C)$ is closed in $A \times I$.
Since both $X \times \{0\}$ and $A \times I$ are closed subsets of $Z$, each preimage is closed in $Z$, and their union $F^{-1}(C)$ is closed in $Z$.
Hence $F$ is continuous on $Z$.
