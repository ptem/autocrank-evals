+++
title = "Positive semidefiniteness via principal minors, nullspace, and Schur complement"
kind = "lemma"
+++

## Statement

Let $S \in \mathbb{R}^{m \times m}$ be a real symmetric matrix.
1. $S$ is positive semidefinite ($S \succeq 0$, meaning $x^T S x \ge 0$ for all $x \in \mathbb{R}^m$) if and only if every principal minor $\det(S[K, K])$ (over all nonempty subsets $K \subseteq \{0, \dots, m-1\}$, contiguous or non-contiguous) is nonnegative.
2. If $S \succeq 0$ and $v \in \mathbb{R}^m$ satisfies $v^T S v = 0$, then $S v = 0$.
3. Write $S$ in block form $S = \begin{pmatrix} D & f \\ f^T & \eta \end{pmatrix}$ with $D \in \mathbb{R}^{(m-1)\times(m-1)}$, $f \in \mathbb{R}^{m-1}$, and $\eta \in \mathbb{R}$. If $D$ is positive definite ($D \succ 0$), then $S \succeq 0$ if and only if $\det(S) \ge 0$, and $S \succ 0$ if and only if $\det(S) > 0$.
4. If $Q \in \mathbb{R}^{m \times m}$ is invertible, then $S \succeq 0$ if and only if $Q^T S Q \succeq 0$.

## Proof

1. For part (1), if $S \succeq 0$, then for every nonempty $K \subseteq \{0, \dots, m-1\}$ and every $y \in \mathbb{R}^{|K|}$, padding $y$ with zeros outside $K$ gives $y^T S[K, K] y \ge 0$, so $S[K, K] \succeq 0$ and all eigenvalues of $S[K, K]$ are nonnegative, whence $\det(S[K, K]) \ge 0$.
2. Conversely, suppose $\det(S[K, K]) \ge 0$ for every nonempty $K \subseteq \{0, \dots, m-1\}$. For any $\rho > 0$, expand $\det(S + \rho K_m)$ by multilinearity along rows and columns to get $\det((S + \rho K_m)[L, L]) = \rho^{|L|} + \sum_{\emptyset \neq K \subseteq L} \rho^{|L|-|K|} \det(S[K, K]) > 0$ for every leading index block $L = \{0, \dots, k-1\}$.
3. Applying leading-principal-minor positivity to $S + \rho K_m$ via induction on $m$ (using part (3) below at each step) gives $S + \rho K_m \succ 0$ for every $\rho > 0$.
4. Letting $\rho \downarrow 0$ in $x^T (S + \rho K_m) x > 0$ yields $x^T S x \ge 0$ for all $x \in \mathbb{R}^m$, establishing part (1).
5. For part (2), let $S \succeq 0$ and $v^T S v = 0$. For any $u \in \mathbb{R}^m$ and $t \in \mathbb{R}$, $0 \le (v + t u)^T S (v + t u) = 2 t (u^T S v) + t^2 (u^T S u)$.
6. Dividing by $t$ and letting $t \to 0^+$ and $t \to 0^-$ forces $u^T S v = 0$ for every $u \in \mathbb{R}^m$, so $S v = 0$.
7. For part (3), suppose $D \succ 0$. Define the upper-triangular unit-determinant matrix $P := \begin{pmatrix} K_{m-1} & -D^{-1} f \\ 0 & 1 \end{pmatrix}$.
8. Direct block multiplication gives $P^T S P = \begin{pmatrix} D & 0 \\ 0 & \eta - f^T D^{-1} f \end{pmatrix}$, and taking determinants gives $\det(S) = \det(P^T S P) = \det(D) (\eta - f^T D^{-1} f)$.
9. Since $D \succ 0$ has $\det(D) > 0$, we have $\eta - f^T D^{-1} f \ge 0$ (respectively $> 0$) if and only if $\det(S) \ge 0$ (respectively $> 0$), and block-diagonal congruence $P^T S P \succeq 0 \iff S \succeq 0$ (and $P^T S P \succ 0 \iff S \succ 0$) proves part (3).
10. For part (4), the map $y \mapsto Q y$ is a bijection on $\mathbb{R}^m$, so $y^T (Q^T S Q) y = (Q y)^T S (Q y) \ge 0$ for all $y \in \mathbb{R}^m$ if and only if $x^T S x \ge 0$ for all $x \in \mathbb{R}^m$.
