+++
title = "Block positive semidefinite characterization of matrix geometric mean lower bounds"
kind = "claim"
+++

## Statement

Let $A, B \in M_n(\mathbb{R})$ be symmetric positive definite matrices, and define their matrix geometric mean $A \# B = A^{1/2}(A^{-1/2} B A^{-1/2})^{1/2} A^{1/2}$.
Then for every symmetric positive definite matrix $T \in M_n(\mathbb{R})$, one has $A \# B \succeq T$ in the Loewner order if and only if the $2n \times 2n$ block matrix $M = \begin{pmatrix} A & T \\ T & B \end{pmatrix}$ is positive semidefinite.

## Proof

By congruence with $\operatorname{diag}(B^{-1/2}, B^{-1/2})$ and the Schur complement criterion for $B \succ 0$, $M \succeq 0$ holds if and only if $A \succeq T B^{-1} T$, which is equivalent to $B^{-1/2} A B^{-1/2} \succeq (B^{-1/2} T B^{-1/2})^2$.
Notice that $A \# B = B^{1/2}(B^{-1/2} A B^{-1/2})^{1/2} B^{1/2}$, so $A \# B \succeq T$ holds if and only if $(B^{-1/2} A B^{-1/2})^{1/2} \succeq B^{-1/2} T B^{-1/2}$.
Setting $X = (B^{-1/2} A B^{-1/2})^{1/2} \succ 0$ and $Y = B^{-1/2} T B^{-1/2} \succ 0$, the condition $M \succeq 0$ reads $X^2 \succeq Y^2$, while $A \# B \succeq T$ reads $X \succeq Y$.
Because the square root is operator monotone on positive definite matrices, $X^2 \succeq Y^2$ implies $X \succeq Y$, proving the backward implication.
Conversely, squaring both sides of $X \succeq Y \succ 0$ yields $X^2 \succeq Y^2$, which gives $A \succeq T B^{-1} T$ and therefore $M \succeq 0$.
