+++
title = "Determinant reduction for a partitioned square matrix with commuting lower blocks"
kind = "claim"

[[checks]]
id = "check-commuting-block-det"
kind = "falsification"
path = "checks/check-commuting-block-det.py"
desc = "Verify det(M) = det(AD - BC) for commuting pairs CD = DC including singular D"
+++

## Statement

Let $n \ge 1$ be an integer, and let $A, B, C, D \in M_n(\mathbb{R})$ be real $n \times n$ matrices satisfying $CD = DC$. Form the partitioned matrix $M := \begin{pmatrix} A & B \\ C & D \end{pmatrix} \in M_{2n}(\mathbb{R})$. Then $\det(M) = \det(AD - BC)$.

## Proof

1. First assume that $D \in M_n(\mathbb{R})$ is invertible, so that $D^{-1} \in M_n(\mathbb{R})$ exists.
2. Define the upper block-triangular matrix $U := \begin{pmatrix} I_n & B D^{-1} \\ 0 & I_n \end{pmatrix}$ and lower block-triangular matrix $L := \begin{pmatrix} A - B D^{-1} C & 0 \\ C & D \end{pmatrix}$ in $M_{2n}(\mathbb{R})$.
3. Computing the four $n \times n$ blocks of $UL$ gives $(1,1)$ block $A - B D^{-1} C + B D^{-1} C = A$, $(1,2)$ block $B D^{-1} D = B$, $(2,1)$ block $C$, and $(2,2)$ block $D$, so $M = UL$.
4. Taking determinants gives $\det(M) = \det(U)\det(L) = 1 \cdot \det(A - B D^{-1} C)\det(D) = \det((A - B D^{-1} C) D)$.
5. Distributing $D$ from the right yields $(A - B D^{-1} C) D = A D - B D^{-1} C D$.
6. By the commutation hypothesis $C D = D C$, we have $B D^{-1} C D = B D^{-1} D C = B I_n C = B C$.
7. Substituting Step 6 into Steps 4 and 5 proves $\det(M) = \det(A D - B C)$ whenever $D$ is invertible.
8. Now allow $D$ to be arbitrary (possibly singular), and for each real parameter $t \in \mathbb{R}$ define $D_t := D + t I_n$.
9. Check commutation with $C$: $C D_t = C(D + t I_n) = CD + t C = DC + t C = (D + t I_n) C = D_t C$ for every $t \in \mathbb{R}$.
10. Consider the polynomial $p(t) := \det(D + t I_n) \in \mathbb{R}[t]$, which is monic of degree $n$ in $t$.
11. Because a nonzero polynomial of degree $n$ over $\mathbb{R}$ has at most $n$ real roots, there exists $\delta > 0$ such that $p(t) \neq 0$ for all $t \in (0, \delta)$.
12. Hence $D_t$ is invertible and satisfies $C D_t = D_t C$ for every $t \in (0, \delta)$.
13. Applying the invertible case (Steps 1 through 7) to the quadruple $(A, B, C, D_t)$ yields $\det\begin{pmatrix} A & B \\ C & D_t \end{pmatrix} = \det(A D_t - B C)$ for all $t \in (0, \delta)$.
14. Define the real polynomial $q(t) := \det\begin{pmatrix} A & B \\ C & D + t I_n \end{pmatrix} - \det(A(D + t I_n) - B C) \in \mathbb{R}[t]$.
15. By Step 13, $q(t) = 0$ for infinitely many real numbers $t \in (0, \delta)$.
16. A polynomial with infinitely many roots must be identically zero, so $q(t) = 0$ for all $t \in \mathbb{R}$.
17. Evaluating $q(0) = 0$ gives $\det(M) = \det(A D - B C)$ for every $D \in M_n(\mathbb{R})$ with $CD = DC$.
