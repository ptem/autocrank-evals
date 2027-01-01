+++
title = "Positive semidefiniteness via principal minors, nullspace, and Schur complement"
kind = "claim"
+++

## Statement

Let $M \in \mathbb{R}^{m \times m}$ be a real symmetric matrix.
1. $M$ is positive semidefinite ($M \succeq 0$, meaning $x^T M x \ge 0$ for all $x \in \mathbb{R}^m$) if and only if every principal minor $\det(M[I, I])$ (over all nonempty subsets $I \subseteq \{0, \dots, m-1\}$, contiguous or non-contiguous) is nonnegative.
2. If $M \succeq 0$ and $v \in \mathbb{R}^m$ satisfies $v^T M v = 0$, then $M v = 0$.
3. Write $M$ in block form $M = \begin{pmatrix} A & w \\ w^T & \beta \end{pmatrix}$ with $A \in \mathbb{R}^{(m-1)\times(m-1)}$, $w \in \mathbb{R}^{m-1}$, and $\beta \in \mathbb{R}$. If $A$ is positive definite ($A \succ 0$), then $M \succeq 0$ if and only if $\det(M) \ge 0$, and $M \succ 0$ if and only if $\det(M) > 0$.
4. If $Q \in \mathbb{R}^{m \times m}$ is invertible, then $M \succeq 0$ if and only if $Q^T M Q \succeq 0$.

## Proof

1. For part (1), if $M \succeq 0$, then for every nonempty $I \subseteq \{0, \dots, m-1\}$ and every $y \in \mathbb{R}^{|I|}$, padding $y$ with zeros outside $I$ gives $y^T M[I, I] y \ge 0$, so $M[I, I] \succeq 0$ and all eigenvalues of $M[I, I]$ are nonnegative, whence $\det(M[I, I]) \ge 0$.
2. Conversely, suppose $\det(M[I, I]) \ge 0$ for every nonempty $I \subseteq \{0, \dots, m-1\}$. For any $\varepsilon > 0$, expand $\det(M + \varepsilon I_m)$ by multilinearity along rows and columns to get $\det((M + \varepsilon I_m)[J, J]) = \varepsilon^{|J|} + \sum_{\emptyset \neq I \subseteq J} \varepsilon^{|J|-|I|} \det(M[I, I]) > 0$ for every leading index block $J = \{0, \dots, k-1\}$.
3. Applying leading-principal-minor positivity to $M + \varepsilon I_m$ via induction on $m$ (using part (3) below at each step) gives $M + \varepsilon I_m \succ 0$ for every $\varepsilon > 0$.
4. Letting $\varepsilon \downarrow 0$ in $x^T (M + \varepsilon I_m) x > 0$ yields $x^T M x \ge 0$ for all $x \in \mathbb{R}^m$, establishing part (1).
5. For part (2), let $M \succeq 0$ and $v^T M v = 0$. For any $u \in \mathbb{R}^m$ and $t \in \mathbb{R}$, $0 \le (v + t u)^T M (v + t u) = 2 t (u^T M v) + t^2 (u^T M u)$.
6. Dividing by $t$ and letting $t \to 0^+$ and $t \to 0^-$ forces $u^T M v = 0$ for every $u \in \mathbb{R}^m$, so $M v = 0$.
7. For part (3), suppose $A \succ 0$. Define the upper-triangular unit-determinant matrix $P := \begin{pmatrix} I_{m-1} & -A^{-1} w \\ 0 & 1 \end{pmatrix}$.
8. Direct block multiplication gives $P^T M P = \begin{pmatrix} A & 0 \\ 0 & \beta - w^T A^{-1} w \end{pmatrix}$, and taking determinants gives $\det(M) = \det(P^T M P) = \det(A) (\beta - w^T A^{-1} w)$.
9. Since $A \succ 0$ has $\det(A) > 0$, we have $\beta - w^T A^{-1} w \ge 0$ (respectively $> 0$) if and only if $\det(M) \ge 0$ (respectively $> 0$), and block-diagonal congruence $P^T M P \succeq 0 \iff M \succeq 0$ (and $P^T M P \succ 0 \iff M \succ 0$) proves part (3).
10. For part (4), the map $y \mapsto Q y$ is a bijection on $\mathbb{R}^m$, so $y^T (Q^T M Q) y = (Q y)^T M (Q y) \ge 0$ for all $y \in \mathbb{R}^m$ if and only if $x^T M x \ge 0$ for all $x \in \mathbb{R}^m$.
