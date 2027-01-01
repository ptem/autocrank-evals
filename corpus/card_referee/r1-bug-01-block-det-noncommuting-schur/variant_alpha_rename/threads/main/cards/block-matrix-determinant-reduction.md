+++
title = "Determinant reduction for a partitioned square matrix with invertible lower-right block"
kind = "claim"

[[checks]]
id = "check-block-det"
kind = "falsification"
path = "checks/check-block-det.py"
desc = "Verify det(W) = det(PS - QR) across scalar and commuting polynomial block matrices"
+++

## Statement

Let $d \ge 1$ be an integer, and let $P, Q, R, S \in M_d(\mathbb{R})$ be real $d \times d$ matrices such that $S$ is invertible. Form the partitioned matrix $W := \begin{pmatrix} P & Q \\ R & S \end{pmatrix} \in M_{2d}(\mathbb{R})$. Then $\det(W) = \det(PS - QR)$.

## Proof

1. Because $S \in M_d(\mathbb{R})$ is invertible, its inverse $S^{-1} \in M_d(\mathbb{R})$ exists.
2. Define the upper block-triangular matrix $E := \begin{pmatrix} I_d & Q S^{-1} \\ 0 & I_d \end{pmatrix} \in M_{2d}(\mathbb{R})$.
3. Define the lower block-triangular matrix $F := \begin{pmatrix} P - Q S^{-1} R & 0 \\ R & S \end{pmatrix} \in M_{2d}(\mathbb{R})$.
4. Compute the four $d \times d$ blocks of the matrix product $EF$ directly.
5. The $(1, 1)$ block of $EF$ equals $I_d (P - Q S^{-1} R) + Q S^{-1} R = P$.
6. The $(1, 2)$ block of $EF$ equals $I_d \cdot 0 + Q S^{-1} S = Q$.
7. The $(2, 1)$ block of $EF$ equals $0 \cdot (P - Q S^{-1} R) + I_d R = R$, and the $(2, 2)$ block equals $0 \cdot 0 + I_d S = S$.
8. Therefore we have the exact block factorization $W = EF$.
9. By multiplicativity of the determinant on $M_{2d}(\mathbb{R})$, we obtain $\det(W) = \det(E)\det(F)$.
10. Because $E$ is upper triangular with all diagonal entries equal to $1$, we have $\det(E) = 1$.
11. Because $F$ is lower block-triangular with diagonal blocks $P - Q S^{-1} R$ and $S$, its determinant factors as $\det(F) = \det(P - Q S^{-1} R)\det(S)$.
12. Combining Steps 9 through 11 and using multiplicativity of the determinant on $M_d(\mathbb{R})$ gives $\det(W) = \det((P - Q S^{-1} R) S)$.
13. Distributing $S$ from the right yields $(P - Q S^{-1} R) S = P S - Q S^{-1} R S$.
14. Reordering the factors $R$ and $S$ in the second term gives $Q S^{-1} R S = Q S^{-1} S R = Q I_d R = Q R$.
15. Substituting Step 14 into Step 13 gives the simplified matrix identity $(P - Q S^{-1} R) S = P S - Q R$.
16. Inserting Step 15 into Step 12 yields $\det(W) = \det(P S - Q R)$.
17. This establishes the determinant reduction formula for every $d \ge 1$ and invertible $S$.
