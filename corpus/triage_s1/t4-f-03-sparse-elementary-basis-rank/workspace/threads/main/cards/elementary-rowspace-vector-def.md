+++
title = "Elementary vectors and zero-index column submatrices"
kind = "definition"
+++

## Statement

Let $A \in \mathbb{R}^{m \times n}$ be a matrix of full row rank $m \ge 1$ with no zero columns. For a vector $x = (x_1, \dots, x_n) \in \operatorname{rowspace}(A)$, let $\operatorname{supp}(x) := \{j \in \{1, \dots, n\} : x_j \ne 0\}$ denote its support and $J(x) := \{1, \dots, n\} \setminus \operatorname{supp}(x)$ its zero-index set. A nonzero vector $x \in \operatorname{rowspace}(A)$ is *elementary* if no nonzero vector $y \in \operatorname{rowspace}(A)$ has strictly smaller support $\operatorname{supp}(y) \subsetneq \operatorname{supp}(x)$ (equivalently, $J(x)$ is maximal under inclusion among index sets $J$ with $\operatorname{rank}(A[:, J]) = m - 1$, where $A[:, J]$ denotes the submatrix of columns indexed by $J$).
