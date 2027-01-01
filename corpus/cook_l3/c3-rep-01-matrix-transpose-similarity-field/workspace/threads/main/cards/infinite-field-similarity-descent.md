+++
title = "Descent of matrix similarity from a field extension over an infinite base field"
kind = "claim"
+++

## Statement

Let $F$ be an **infinite** field, let $K / F$ be a field extension, and let $A, B \in M_n(F)$ ($n \ge 1$). If there exists an invertible matrix $X \in GL_n(K)$ with $X A = B X$, then there exists an invertible matrix $P \in GL_n(F)$ with $P A = B P$.

## Proof

1. Consider the homogeneous $F$-linear system $Y A - B Y = 0$ for $Y \in M_n(F)$, and let $W_F := \{Y \in M_n(F) : Y A = B Y\}$ be its solution subspace over $F$.
2. Because the system has coefficients in $F$, row reduction over $F$ produces an $F$-basis $Y_1, \dots, Y_d$ of $W_F$ that also spans the $K$-solution space $W_K := \{Y \in M_n(K) : Y A = B Y\}$ over $K$.
3. Define the polynomial $f(x_1, \dots, x_d) := \det(x_1 Y_1 + \dots + x_d Y_d) \in F[x_1, \dots, x_d]$.
4. Because $X \in W_K \cap GL_n(K)$ can be written as $X = \sum_{j=1}^d c_j Y_j$ with $c_j \in K$ and $f(c_1, \dots, c_d) = \det(X) \neq 0$, the polynomial $f$ is not the zero polynomial in $F[x_1, \dots, x_d]$.
5. Because $F$ is infinite, a nonzero polynomial in $F[x_1, \dots, x_d]$ cannot vanish at all points of $F^d$ (by induction on $d$ using that a univariate polynomial of degree $N$ has at most $N$ roots).
6. Choose $(t_1, \dots, t_d) \in F^d$ with $f(t_1, \dots, t_d) \neq 0$; then $P := \sum_{j=1}^d t_j Y_j \in W_F$ satisfies $\det(P) \neq 0$ and $P A = B P$.
