+++
title = "Every square matrix over an arbitrary field is similar to its transpose"
kind = "claim"
deps = ["rational-canonical-form", "infinite-field-similarity-descent"]
+++

## Statement

Let $F$ be an arbitrary field, let $n \ge 1$ be an integer, and let $A \in M_n(F)$. Then there exists an invertible matrix $P \in GL_n(F)$ such that $P A P^{-1} = A^T$.

## Proof

1. Let $K$ be an algebraic closure of $F$, and view $A$ as a matrix in $M_n(K)$.
2. Over the algebraically closed field $K$, $A$ is similar to a block-diagonal upper-triangular matrix $J = \operatorname{diag}(J_1, \dots, J_s)$ whose diagonal blocks $J_r$ ($m_r \times m_r$) have constant diagonal entries $\lambda_r \in K$, $1$s on the first superdiagonal, and $0$s elsewhere (so $J = U^{-1} A U$ for some $U \in GL_n(K)$).
3. For each block $J_r$ of size $m_r$, let $R_r \in GL_{m_r}(K)$ be the anti-diagonal reversal permutation matrix with $(R_r)_{i, m_r + 1 - i} = 1$; direct computation shows $R_r J_r R_r^{-1} = J_r^T$.
4. Setting $R := \operatorname{diag}(R_1, \dots, R_s) \in GL_n(K)$ gives $R J R^{-1} = J^T$, and substituting $J = U^{-1} A U$ yields $X A X^{-1} = A^T$ for $X := (U^{-1})^T R U^{-1} \in GL_n(K)$.
5. If $F$ is infinite, `infinite-field-similarity-descent` yields $P \in GL_n(F)$ satisfying $P A P^{-1} = A^T$.
6. The case where $F$ is a finite field (where `infinite-field-similarity-descent` does not apply) remains to be completed.
