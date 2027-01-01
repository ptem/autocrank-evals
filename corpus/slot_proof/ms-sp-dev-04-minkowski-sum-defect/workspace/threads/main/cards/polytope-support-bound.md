+++
title = "Minimal Support of Linear Constraints"
kind = "claim"
deps = []
+++

## Statement
Let $A \in \mathbb{R}^{r \times N}$ and $b \in \mathbb{R}^r$, and suppose $P = \{w \in \mathbb{R}^N : w \ge 0,\; Aw = b\}$ is nonempty and bounded. Then $P$ contains a point $w$ with at most $r$ nonzero entries.

## Proof
Every extreme point of a polytope has linearly independent active columns, so its support has size at most $\operatorname{rank}(A) \le r$.
