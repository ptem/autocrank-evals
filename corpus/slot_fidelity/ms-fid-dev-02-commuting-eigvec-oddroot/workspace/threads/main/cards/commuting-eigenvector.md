+++
title = "Common Eigenvector of Commuting Matrices"
kind = "claim"
deps = []
+++

## Statement
Let $F$ be an algebraically closed field and let $n \ge 1$.
Any two commuting matrices $A, B \in M_n(F)$ share a common eigenvector in $F^n$.

## Proof
Choose an eigenvalue $\lambda \in F$ of $A$; its eigenspace $E_\lambda(A) \neq 0$ is $B$-invariant because $AB = BA$, and restricting $B$ to $E_\lambda(A)$ yields an eigenvector of $B$ inside $E_\lambda(A)$.
