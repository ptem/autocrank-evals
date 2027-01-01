+++
title = "Surjective endomorphisms of finite free modules are isomorphisms"
kind = "lemma"
+++

## Statement

Let $A$ be a commutative ring with $1$ and let $n \ge 1$. Every surjective $A$-linear endomorphism $\theta : A^n \to A^n$ is an isomorphism; equivalently, the matrix $M \in M_n(A)$ of $\theta$ in the standard basis has $\det(M) \in A^\times$.

## Proof

1. Let $e_1, \dots, e_n$ be the standard basis of $A^n$ and let $M \in M_n(A)$ be the matrix of $\theta$ with respect to this basis, so $\theta(z) = M z$ for column vectors $z \in A^n$.
2. Because $\theta : A^n \to A^n$ is surjective, for each $j \in \{1, \dots, n\}$ we can choose a vector $b_j \in A^n$ such that $\theta(b_j) = e_j$.
3. Let $U \in M_n(A)$ be the $n \times n$ matrix whose $j$-th column is $b_j$.
4. Then the $j$-th column of $M U$ is $M b_j = \theta(b_j) = e_j$ for each $j = 1, \dots, n$, so $M U = J_n$.
5. Taking determinants over the commutative ring $A$ gives $\det(M) \det(U) = \det(M U) = \det(J_n) = 1$.
6. Hence $x := \det(M)$ is a unit in $A$ with inverse $x^{-1} = \det(U)$.
7. Letting $\operatorname{adj}(M) \in M_n(A)$ denote the classical adjugate matrix of $M$, the cofactor identity gives $M \cdot (x^{-1} \operatorname{adj}(M)) = (x^{-1} \operatorname{adj}(M)) \cdot M = J_n$.
8. Therefore $M$ is two-sided invertible in $M_n(A)$ and $\theta : A^n \to A^n$ is an isomorphism.
