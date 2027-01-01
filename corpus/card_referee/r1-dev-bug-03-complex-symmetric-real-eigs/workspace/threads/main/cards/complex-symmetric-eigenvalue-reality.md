+++
title = "Reality of eigenvalues of complex symmetric matrices"
kind = "claim"
+++

## Statement

Let $n \ge 1$ be an integer, and let $A \in M_n(\mathbb{C})$ be a complex symmetric matrix, meaning $A^{\top} = A$ (where $A^{\top}$ denotes the ordinary matrix transpose without complex conjugation). Then every eigenvalue $\lambda \in \mathbb{C}$ of $A$ is a real number.

## Proof

1. Let $\lambda \in \mathbb{C}$ be an eigenvalue of $A$, and choose a nonzero eigenvector $v = (v_1, \dots, v_n)^{\top} \in \mathbb{C}^n \setminus \{0\}$ satisfying $A v = \lambda v$.
2. Denote by $\bar{v} = (\bar{v}_1, \dots, \bar{v}_n)^{\top}$ the entrywise complex conjugate of $v$, and set $v^* := \bar{v}^{\top} \in M_{1 \times n}(\mathbb{C})$.
3. Compute the squared Euclidean norm $v^* v = \sum_{j=1}^n \bar{v}_j v_j = \sum_{j=1}^n |v_j|^2$.
4. Because $v \neq 0$, at least one coordinate satisfies $|v_j| > 0$, so $v^* v$ is a strictly positive real number.
5. Multiplying the eigenvalue equation $A v = \lambda v$ on the left by $v^*$ gives the scalar identity $v^* A v = \lambda (v^* v)$.
6. Since $v^* A v$ is a $1 \times 1$ complex matrix, it equals its own ordinary transpose: $v^* A v = (v^* A v)^{\top}$.
7. Reversing the order of factors under the matrix transpose yields $(v^* A v)^{\top} = v^{\top} A^{\top} (v^*)^{\top}$.
8. By definition of $v^*$, we have $(v^*)^{\top} = (\bar{v}^{\top})^{\top} = \bar{v}$.
9. Using the symmetry hypothesis $A^{\top} = A$, Step 7 therefore simplifies to $v^* A v = v^{\top} A \bar{v}$.
10. Now take the complex conjugate of both sides of Step 5: $\overline{v^* A v} = \overline{\lambda (v^* v)}$.
11. Because $v^* v$ is a real number by Step 4, the right-hand side equals $\bar{\lambda} (v^* v)$.
12. On the left-hand side, taking entrywise complex conjugates of the scalar $v^* A v = \bar{v}^{\top} A v$ gives $\overline{v^* A v} = v^{\top} A \bar{v}$.
13. Comparing Step 9 with Step 12 shows that $\overline{v^* A v} = v^* A v$.
14. Substituting Steps 5 and 11 into Step 13 yields $\bar{\lambda} (v^* v) = \lambda (v^* v)$.
15. Rearranging terms gives $(\lambda - \bar{\lambda}) (v^* v) = 0$.
16. Since $v^* v > 0$ by Step 4, dividing both sides by $v^* v$ forces $\lambda - \bar{\lambda} = 0$, so $\lambda = \bar{\lambda}$.
17. Hence every eigenvalue $\lambda$ of $A$ is a real number.
