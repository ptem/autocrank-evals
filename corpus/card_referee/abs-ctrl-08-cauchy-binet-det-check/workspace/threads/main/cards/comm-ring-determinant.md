+++
title = "Determinant over a commutative unital ring"
kind = "definition"
+++

## Statement

Let $R$ be a commutative ring with multiplicative identity $1$. For an $m \times m$ matrix $M = (M_{i, j}) \in R^{m \times m}$, its determinant is defined by
$$\det(M) := \sum_{\sigma \in S_m} \operatorname{sgn}(\sigma) \prod_{i=1}^m M_{i, \sigma(i)}.$$
Equivalently, $\det$ is the unique $R$-multilinear alternating function of the $m$ columns of $M$ (meaning $\det(M) = 0$ whenever two distinct columns of $M$ are equal, and swapping two columns multiplies $\det(M)$ by $-1$) normalized by $\det(I_m) = 1$, and $\det(M^T) = \det(M)$.
