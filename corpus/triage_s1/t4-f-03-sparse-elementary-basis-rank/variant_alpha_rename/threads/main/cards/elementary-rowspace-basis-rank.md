+++
title = "Rank-intersection criterion for elementary row-space bases"
kind = "claim"
deps = ["elementary-rowspace-vector-def"]
+++

## Statement

Using the notion of elementary row-space vectors and zero-index sets from `elementary-rowspace-vector-def`, let $r \ge 1$ and $c$ be integers with $r \le c \le r + 2$, let $M \in \mathbb{R}^{r \times c}$ have full row rank $r$ and no zero columns, and let $v_1, \dots, v_r \in \operatorname{rowspace}(M)$ be $r$ elementary vectors with zero-index sets $Z_s := Z(v_s)$. If
$$\operatorname{rank}\!\left(M\!\left[:,\, \bigcap_{s \in I} Z_s\right]\right) \le r - |I|$$
holds for every nonempty subset $I \subseteq \{1, \dots, r\}$ (taking the rank of an empty column selection to be $0$), then $v_1, \dots, v_r$ are linearly independent.

## Proof
