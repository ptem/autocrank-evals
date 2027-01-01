+++
title = "Elementary vectors and zero-index column submatrices"
kind = "definition"
+++

## Statement

Let $M \in \mathbb{R}^{r \times c}$ be a matrix of full row rank $r \ge 1$ with no zero columns. For a vector $v = (v_1, \dots, v_c) \in \operatorname{rowspace}(M)$, let $\operatorname{supp}(v) := \{j \in \{1, \dots, c\} : v_j \ne 0\}$ denote its support and $Z(v) := \{1, \dots, c\} \setminus \operatorname{supp}(v)$ its zero-index set. A nonzero vector $v \in \operatorname{rowspace}(M)$ is *elementary* if no nonzero vector $u \in \operatorname{rowspace}(M)$ has strictly smaller support $\operatorname{supp}(u) \subsetneq \operatorname{supp}(v)$ (equivalently, $Z(v)$ is maximal under inclusion among index sets $Z$ with $\operatorname{rank}(M[:, Z]) = r - 1$, where $M[:, Z]$ denotes the submatrix of columns indexed by $Z$).
