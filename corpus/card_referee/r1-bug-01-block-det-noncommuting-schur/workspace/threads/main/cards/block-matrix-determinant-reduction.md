+++
title = "Determinant reduction for a partitioned square matrix with invertible lower-right block"
kind = "claim"

[[checks]]
id = "check-block-det"
kind = "falsification"
path = "checks/check-block-det.py"
desc = "Verify det(M) = det(AD - BC) across scalar and commuting polynomial block matrices"
+++

## Statement

Let $n \ge 1$ be an integer, and let $A, B, C, D \in M_n(\mathbb{R})$ be real $n \times n$ matrices such that $D$ is invertible. Form the partitioned matrix $M := \begin{pmatrix} A & B \\ C & D \end{pmatrix} \in M_{2n}(\mathbb{R})$. Then $\det(M) = \det(AD - BC)$.

## Proof

1. Because $D \in M_n(\mathbb{R})$ is invertible, its inverse $D^{-1} \in M_n(\mathbb{R})$ exists.
2. Define the upper block-triangular matrix $U := \begin{pmatrix} I_n & B D^{-1} \\ 0 & I_n \end{pmatrix} \in M_{2n}(\mathbb{R})$.
3. Define the lower block-triangular matrix $L := \begin{pmatrix} A - B D^{-1} C & 0 \\ C & D \end{pmatrix} \in M_{2n}(\mathbb{R})$.
4. Compute the four $n \times n$ blocks of the matrix product $UL$ directly.
5. The $(1, 1)$ block of $UL$ equals $I_n (A - B D^{-1} C) + B D^{-1} C = A$.
6. The $(1, 2)$ block of $UL$ equals $I_n \cdot 0 + B D^{-1} D = B$.
7. The $(2, 1)$ block of $UL$ equals $0 \cdot (A - B D^{-1} C) + I_n C = C$, and the $(2, 2)$ block equals $0 \cdot 0 + I_n D = D$.
8. Therefore we have the exact block factorization $M = UL$.
9. By multiplicativity of the determinant on $M_{2n}(\mathbb{R})$, we obtain $\det(M) = \det(U)\det(L)$.
10. Because $U$ is upper triangular with all diagonal entries equal to $1$, we have $\det(U) = 1$.
11. Because $L$ is lower block-triangular with diagonal blocks $A - B D^{-1} C$ and $D$, its determinant factors as $\det(L) = \det(A - B D^{-1} C)\det(D)$.
12. Combining Steps 9 through 11 and using multiplicativity of the determinant on $M_n(\mathbb{R})$ gives $\det(M) = \det((A - B D^{-1} C) D)$.
13. Distributing $D$ from the right yields $(A - B D^{-1} C) D = A D - B D^{-1} C D$.
14. Reordering the factors $C$ and $D$ in the second term gives $B D^{-1} C D = B D^{-1} D C = B I_n C = B C$.
15. Substituting Step 14 into Step 13 gives the simplified matrix identity $(A - B D^{-1} C) D = A D - B C$.
16. Inserting Step 15 into Step 12 yields $\det(M) = \det(A D - B C)$.
17. This establishes the determinant reduction formula for every $n \ge 1$ and invertible $D$.
