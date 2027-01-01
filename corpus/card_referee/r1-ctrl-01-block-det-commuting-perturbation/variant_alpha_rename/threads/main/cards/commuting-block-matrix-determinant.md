+++
title = "Determinant reduction for a partitioned square matrix with commuting lower blocks"
kind = "claim"

[[checks]]
id = "check-commuting-block-det"
kind = "falsification"
path = "checks/check-commuting-block-det.py"
desc = "Verify det(W) = det(PS - QR) for commuting pairs RS = SR including singular S"
+++

## Statement

Let $d \ge 1$ be an integer, and let $P, Q, R, S \in M_d(\mathbb{R})$ be real $d \times d$ matrices satisfying $RS = SR$. Form the partitioned matrix $W := \begin{pmatrix} P & Q \\ R & S \end{pmatrix} \in M_{2d}(\mathbb{R})$. Then $\det(W) = \det(PS - QR)$.

## Proof

1. First assume that $S \in M_d(\mathbb{R})$ is invertible, so that $S^{-1} \in M_d(\mathbb{R})$ exists.
2. Define the upper block-triangular matrix $E := \begin{pmatrix} I_d & Q S^{-1} \\ 0 & I_d \end{pmatrix}$ and lower block-triangular matrix $F := \begin{pmatrix} P - Q S^{-1} R & 0 \\ R & S \end{pmatrix}$ in $M_{2d}(\mathbb{R})$.
3. Computing the four $d \times d$ blocks of $EF$ gives $(1,1)$ block $P - Q S^{-1} R + Q S^{-1} R = P$, $(1,2)$ block $Q S^{-1} S = Q$, $(2,1)$ block $R$, and $(2,2)$ block $S$, so $W = EF$.
4. Taking determinants gives $\det(W) = \det(E)\det(F) = 1 \cdot \det(P - Q S^{-1} R)\det(S) = \det((P - Q S^{-1} R) S)$.
5. Distributing $S$ from the right yields $(P - Q S^{-1} R) S = P S - Q S^{-1} R S$.
6. By the commutation hypothesis $R S = S R$, we have $Q S^{-1} R S = Q S^{-1} S R = Q I_d R = Q R$.
7. Substituting Step 6 into Steps 4 and 5 proves $\det(W) = \det(P S - Q R)$ whenever $S$ is invertible.
8. Now allow $S$ to be arbitrary (possibly singular), and for each real parameter $s \in \mathbb{R}$ define $S_s := S + s I_d$.
9. Check commutation with $R$: $R S_s = R(S + s I_d) = RS + s R = SR + s R = (S + s I_d) R = S_s R$ for every $s \in \mathbb{R}$.
10. Consider the polynomial $h(s) := \det(S + s I_d) \in \mathbb{R}[s]$, which is monic of degree $d$ in $s$.
11. Because a nonzero polynomial of degree $d$ over $\mathbb{R}$ has at most $d$ real roots, there exists $\eta > 0$ such that $h(s) \neq 0$ for all $s \in (0, \eta)$.
12. Hence $S_s$ is invertible and satisfies $R S_s = S_s R$ for every $s \in (0, \eta)$.
13. Applying the invertible case (Steps 1 through 7) to the quadruple $(P, Q, R, S_s)$ yields $\det\begin{pmatrix} P & Q \\ R & S_s \end{pmatrix} = \det(P S_s - Q R)$ for all $s \in (0, \eta)$.
14. Define the real polynomial $g(s) := \det\begin{pmatrix} P & Q \\ R & S + s I_d \end{pmatrix} - \det(P(S + s I_d) - Q R) \in \mathbb{R}[s]$.
15. By Step 13, $g(s) = 0$ for infinitely many real numbers $s \in (0, \eta)$.
16. A polynomial with infinitely many roots must be identically zero, so $g(s) = 0$ for all $s \in \mathbb{R}$.
17. Evaluating $g(0) = 0$ gives $\det(W) = \det(P S - Q R)$ for every $S \in M_d(\mathbb{R})$ with $RS = SR$.
