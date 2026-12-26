+++
title = "Proper closed subset covering a Hausdorff space under a selfmap"
kind = "claim"
+++

## Statement

Let $X$ be a Hausdorff topological space and let $f : X \to X$ be a continuous map with $f \neq \mathrm{id}_X$.
Then there exists a proper closed subset $E \subsetneq X$ such that $X = E \cup f(E)$.

## Proof

Since $f \neq \mathrm{id}_X$, choose a point $p \in X$ such that $f(p) \neq p$.
Because $X$ is Hausdorff, there exist disjoint open neighborhoods $U$ of $p$ and $V$ of $f(p)$ in $X$.
Define $W = U \cap f^{-1}(V)$ and $E = X \setminus W$.
Since $f$ is continuous, $W$ is open in $X$, so $E$ is closed; moreover $p \in W$, so $E \subsetneq X$ is a proper closed subset.
Take an arbitrary point $x \in X$. If $x \in E$, then $x \in E \cup f(E)$.
Otherwise $x \in W = U \cap f^{-1}(V)$, and we pick a preimage $y \in X$ satisfying $f(y) = x$.
If $y \in W$, then $y \in f^{-1}(V)$ implies $x = f(y) \in V$, contradicting $x \in U$ and $U \cap V = \emptyset$.
Hence $y \in X \setminus W = E$, so $x = f(y) \in f(E)$. Therefore $X = E \cup f(E)$.
