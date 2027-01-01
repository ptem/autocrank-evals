+++
title = "Weak-star compactness of the closed unit ball in the continuous dual of a complete normed space"
kind = "claim"
+++

## Statement

Let $X$ be a real complete normed vector space and let $B_{X^*} := \{\varphi \in X^* : \|\varphi\|_{X^*} \le 1\}$ be the closed unit ball of its continuous dual $X^*$, equipped with the weak-* topology (the coarsest topology making every evaluation $\varphi \mapsto \varphi(x)$ continuous for $x \in X$). Then $B_{X^*}$ is compact.

## Proof

1. For each $x \in X$, let $I_x := [-\|x\|, \|x\|] \subset \mathbb{R}$, which is compact, and form the product space $P := \prod_{x \in X} I_x$, which is compact by the product compactness theorem.
2. The evaluation map $\iota : B_{X^*} \to P$, $\iota(\varphi) := (\varphi(x))_{x \in X}$, is injective and is a homeomorphism from $(B_{X^*}, \text{weak-*})$ onto $\iota(B_{X^*})$ with the subspace topology from $P$.
3. Because every $\varphi \in B_{X^*}$ satisfies $|\varphi(x)| \le \|x\|$, $\iota(B_{X^*}) = \{g \in P : g(ax + by) = a g(x) + b g(y) \text{ for all } a, b \in \mathbb{R},\; x, y \in X\}$ is an intersection of closed subsets of $P$, hence closed in $P$.
4. A closed subset of a compact space is compact, so $B_{X^*}$ is weak-* compact.
