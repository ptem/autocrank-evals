+++
title = "Compactness of the Dual Operator"
kind = "claim"
deps = []
+++

## Statement
Let $X$ and $Y$ be complete normed vector spaces and let $T \in B(X, Y)$ be a bounded linear operator.
Then $T$ is compact if and only if its dual operator $T^* \in B(Y^*, X^*)$ is compact.

## Proof
If $T$ is compact, $\overline{T(B_X)}$ is compact and $T^*(B_{Y^*})$ restricts to a bounded equicontinuous family on $\overline{T(B_X)}$, hence is precompact. Conversely, $T^*$ compact implies $T^{**}$ compact, and $T$ is the restriction of $T^{**}$ to the closed subspace $X \hookrightarrow X^{**}$.
