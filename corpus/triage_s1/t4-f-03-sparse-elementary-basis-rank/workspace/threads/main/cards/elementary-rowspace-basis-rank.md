+++
title = "Rank-intersection criterion for elementary row-space bases"
kind = "claim"
deps = ["elementary-rowspace-vector-def"]
+++

## Statement

Using the notion of elementary row-space vectors and zero-index sets from `elementary-rowspace-vector-def`, let $m \ge 1$ and $n$ be integers with $m \le n \le m + 2$, let $A \in \mathbb{R}^{m \times n}$ have full row rank $m$ and no zero columns, and let $x_1, \dots, x_m \in \operatorname{rowspace}(A)$ be $m$ elementary vectors with zero-index sets $J_s := J(x_s)$. If
$$\operatorname{rank}\!\left(A\!\left[:,\, \bigcap_{s \in P} J_s\right]\right) \le m - |P|$$
holds for every nonempty subset $P \subseteq \{1, \dots, m\}$ (taking the rank of an empty column selection to be $0$), then $x_1, \dots, x_m$ are linearly independent.

## Proof
