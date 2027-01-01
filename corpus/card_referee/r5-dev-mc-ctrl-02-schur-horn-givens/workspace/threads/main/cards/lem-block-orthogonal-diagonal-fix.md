+++
title = "Block-orthogonal conjugation preserves the leading diagonal entry and spectrum"
kind = "claim"
deps = ["def-majorization-plane-rotations"]
+++

## Statement

For any real symmetric block matrix $B = \begin{pmatrix} d_1 & v^\top \\ v & M \end{pmatrix} \in \mathbb{R}^{n \times n}$ and any $U \in O(n - 1)$, setting $\widetilde{U} = \operatorname{diag}(1, U) \in O(n)$ yields $\widetilde{U}^\top B \widetilde{U} = \begin{pmatrix} d_1 & v^\top U \\ U^\top v & U^\top M U \end{pmatrix}$, which has the same spectrum as $B$, preserves the $(1, 1)$-entry $d_1$, and has trailing diagonal $\operatorname{diag}(U^\top M U)$.
