+++
title = "Trailing principal submatrix remains diagonal after adjacent rotation and swap"
kind = "claim"
deps = ["def-majorization-plane-rotations", "lem-two-by-two-rotation-diagonal"]
+++

## Statement

Let $D_0 = \operatorname{diag}(\lambda_1, \dots, \lambda_n)$ ($n \ge 2$), $k \in \{1, \dots, n - 1\}$, $\theta \in [0, \pi/2]$ achieving diagonal $(d_1, \tilde{\lambda})$ on block $(k, k+1)$, and $P_{1, k} \in O(n)$ swapping coordinates $1$ and $k$. Setting $Q_1 := G_{k, k+1}(\theta) P_{1, k}$, the matrix $Q_1^\top D_0 Q_1$ has $(1, 1)$-entry $d_1$ and a strictly diagonal trailing $(n - 1) \times (n - 1)$ principal submatrix $M$ whose diagonal entries are a permutation of $(\lambda_1, \dots, \lambda_{k-1}, \tilde{\lambda}, \lambda_{k+2}, \dots, \lambda_n)$.
