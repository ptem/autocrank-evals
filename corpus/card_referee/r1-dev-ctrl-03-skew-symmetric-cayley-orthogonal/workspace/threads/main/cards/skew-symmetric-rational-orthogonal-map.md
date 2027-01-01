+++
title = "Orthogonality of the rational transform of a real skew-symmetric matrix"
kind = "claim"
+++

## Statement

Let $n \ge 1$ be an integer, and let $A \in M_n(\mathbb{R})$ be a real skew-symmetric matrix, meaning $A^{\top} = -A$. Then the matrix $I_n + A$ is invertible, and the matrix $Q := (I_n - A)(I_n + A)^{-1}$ is orthogonal, meaning $Q^{\top} Q = I_n$.

## Proof

1. We first show that $\ker(I_n + A) = \{0\}$ by taking an arbitrary vector $v \in \mathbb{R}^n$ satisfying $(I_n + A) v = 0$.
2. For any real vector $v \in \mathbb{R}^n$, the product $v^{\top} A v$ is a $1 \times 1$ real matrix, so it equals its own transpose: $v^{\top} A v = (v^{\top} A v)^{\top}$.
3. Reversing the factors under transpose gives $(v^{\top} A v)^{\top} = v^{\top} A^{\top} v$.
4. Substituting the skew-symmetry hypothesis $A^{\top} = -A$ yields $v^{\top} A v = -v^{\top} A v$.
5. Adding $v^{\top} A v$ to both sides gives $2 (v^{\top} A v) = 0$, hence $v^{\top} A v = 0$.
6. Now multiply the kernel equation $(I_n + A) v = 0$ on the left by $v^{\top}$ to obtain $0 = v^{\top} (I_n + A) v = v^{\top} v + v^{\top} A v$.
7. Using Step 5, this reduces to $v^{\top} v = \sum_{j=1}^n v_j^2 = 0$.
8. Since every coordinate $v_j$ is real, $\sum_{j=1}^n v_j^2 = 0$ forces $v_j = 0$ for all $j$, so $v = 0$.
9. Thus $\ker(I_n + A) = \{0\}$; because $I_n + A \in M_n(\mathbb{R})$ is square, it is invertible.
10. Observe that $(I_n + A)^{\top} = I_n^{\top} + A^{\top} = I_n - A$.
11. Since the transpose of an invertible matrix is invertible with $(M^{\top})^{-1} = (M^{-1})^{\top}$, it follows that $I_n - A$ is invertible and $((I_n + A)^{-1})^{\top} = (I_n - A)^{-1}$.
12. Taking the transpose of $I_n - A$ also gives $(I_n - A)^{\top} = I_n^{\top} - A^{\top} = I_n + A$.
13. Therefore $Q^{\top} = ((I_n - A)(I_n + A)^{-1})^{\top} = ((I_n + A)^{-1})^{\top} (I_n - A)^{\top} = (I_n - A)^{-1} (I_n + A)$.
14. Expanding both products directly shows $(I_n + A)(I_n - A) = I_n - A + A - A^2 = I_n - A^2$ and $(I_n - A)(I_n + A) = I_n + A - A - A^2 = I_n - A^2$.
15. Consequently the two factors commute: $(I_n + A)(I_n - A) = (I_n - A)(I_n + A)$.
16. Computing $Q^{\top} Q$ using Step 13 gives $Q^{\top} Q = (I_n - A)^{-1} (I_n + A)(I_n - A) (I_n + A)^{-1}$.
17. Substituting Step 15 into the middle product yields $Q^{\top} Q = (I_n - A)^{-1} (I_n - A)(I_n + A)(I_n + A)^{-1} = I_n \cdot I_n = I_n$, proving that $Q$ is orthogonal.
