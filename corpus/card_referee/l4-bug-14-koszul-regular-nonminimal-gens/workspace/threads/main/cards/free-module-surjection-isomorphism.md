+++
title = "Surjective endomorphisms of finite free modules are isomorphisms"
kind = "lemma"
+++

## Statement

Let $A$ be a commutative ring with $1$ and let $r \ge 1$. Every surjective $A$-linear endomorphism $\phi : A^r \to A^r$ is an isomorphism; equivalently, the matrix $M \in M_r(A)$ of $\phi$ in the standard basis has $\det(M) \in A^\times$.

## Proof

1. Let $e_1, \dots, e_r$ be the standard basis of $A^r$ and let $M \in M_r(A)$ be the matrix of $\phi$ with respect to this basis, so $\phi(v) = M v$ for column vectors $v \in A^r$.
2. Because $\phi : A^r \to A^r$ is surjective, for each $j \in \{1, \dots, r\}$ we can choose a vector $b_j \in A^r$ such that $\phi(b_j) = e_j$.
3. Let $B \in M_r(A)$ be the $r \times r$ matrix whose $j$-th column is $b_j$.
4. Then the $j$-th column of $M B$ is $M b_j = \phi(b_j) = e_j$ for each $j = 1, \dots, r$, so $M B = I_r$.
5. Taking determinants over the commutative ring $A$ gives $\det(M) \det(B) = \det(M B) = \det(I_r) = 1$.
6. Hence $u := \det(M)$ is a unit in $A$ with inverse $u^{-1} = \det(B)$.
7. Letting $\operatorname{adj}(M) \in M_r(A)$ denote the classical adjugate matrix of $M$, the cofactor identity gives $M \cdot (u^{-1} \operatorname{adj}(M)) = (u^{-1} \operatorname{adj}(M)) \cdot M = I_r$.
8. Therefore $M$ is two-sided invertible in $M_r(A)$ and $\phi : A^r \to A^r$ is an isomorphism.
