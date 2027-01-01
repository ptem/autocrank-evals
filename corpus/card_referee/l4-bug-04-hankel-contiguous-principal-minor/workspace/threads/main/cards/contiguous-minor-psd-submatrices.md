+++
title = "Positive semidefiniteness of contiguous submatrices from nonnegative contiguous minors"
kind = "claim"
deps = ["anti-diagonal-constant-submatrix-def", "psd-principal-minors-and-schur", "strict-positive-contiguous-pd"]
+++

## Statement

Let $H = (a_{i+j})_{0 \le i,j \le n-1}$ be a real $n \times n$ anti-diagonal-constant matrix and fix an integer $1 \le r \le n$. Suppose that every contiguous minor $\det(H^{(s)}_k)$ of $H$ of order $1 \le k \le r$ (for all $0 \le s \le 2(n-k)$) is nonnegative. Then every contiguous submatrix $H^{(s)}_m$ of $H$ of order $1 \le m \le r$ (with $0 \le s \le 2(n-m)$) is positive semidefinite.

## Proof

1. We prove by induction on $m \in \{1, \dots, r\}$ that for every shift $s \in \{0, 1, \dots, 2(n-m)\}$, the symmetric $m \times m$ matrix $H^{(s)}_m = (a_{s+u+v})_{0 \le u,v \le m-1}$ is positive semidefinite.
2. For the base case $m = 1$, each $1 \times 1$ contiguous submatrix is $H^{(s)}_1 = (a_s)$.
3. By hypothesis, its determinant $\det(H^{(s)}_1) = a_s \ge 0$ for all $0 \le s \le 2n - 2$, so $x^T H^{(s)}_1 x = a_s x^2 \ge 0$ for all $x \in \mathbb{R}$, hence $H^{(s)}_1 \succeq 0$.
4. For $m = 2$ (when $r \ge 2$), fix any $0 \le s \le 2(n-2)$ and examine $H^{(s)}_2 = \begin{pmatrix} a_s & a_{s+1} \\ a_{s+1} & a_{s+2} \end{pmatrix}$.
5. Its $1 \times 1$ principal minors are $a_s = \det(H^{(s)}_1) \ge 0$ and $a_{s+2} = \det(H^{(s+2)}_1) \ge 0$, and its $2 \times 2$ principal minor is $\det(H^{(s)}_2) \ge 0$.
6. Since every principal minor of the $2 \times 2$ symmetric matrix $H^{(s)}_2$ is nonnegative, part (1) of `psd-principal-minors-and-schur` gives $H^{(s)}_2 \succeq 0$.
7. Now fix $m$ with $3 \le m \le r$ and assume inductively that $H^{(t)}_q \succeq 0$ holds for every order $1 \le q \le m - 1$ and every valid shift $0 \le t \le 2(n - q)$.
8. Fix an arbitrary shift $s \in \{0, 1, \dots, 2(n-m)\}$ and set $M := H^{(s)}_m$.
9. Consider the three contiguous $(m-1) \times (m-1)$ submatrices $A := H^{(s)}_{m-1}$, $C := H^{(s+1)}_{m-1}$, and $B := H^{(s+2)}_{m-1}$.
10. Observe that $s + 2 \le 2(n-m) + 2 = 2(n - (m-1))$, so all three shifts $s, s+1, s+2$ lie in $\{0, \dots, 2(n-(m-1))\}$.
11. By the induction hypothesis, $A \succeq 0$, $C \succeq 0$, and $B \succeq 0$.
12. Note first that if every contiguous minor of $M$ of order $1 \le k \le m$ is strictly positive, then applying `strict-positive-contiguous-pd` to the $m \times m$ anti-diagonal-constant matrix $M$ yields $M \succ 0$, hence $M \succeq 0$.
13. Next handle the case where the leading $(m-1) \times (m-1)$ principal submatrix $A = H^{(s)}_{m-1}$ is positive definite ($\det(A) > 0$).
14. Write $M$ in block form as $M = \begin{pmatrix} A & w \\ w^T & a_{s+2m-2} \end{pmatrix}$ where $w = (a_{s+m-1}, a_{s+m}, \dots, a_{s+2m-3})^T \in \mathbb{R}^{m-1}$.
15. Since $A \succ 0$ and $\det(M) = \det(H^{(s)}_m) \ge 0$ by hypothesis, part (3) of `psd-principal-minors-and-schur` directly implies $M \succeq 0$.
16. Next handle the boundary case $a_s = 0$.
17. Because $A \succeq 0$ and $e_0^T A e_0 = A_{0,0} = a_s = 0$, part (2) of `psd-principal-minors-and-schur` gives $A e_0 = 0$, meaning $a_s = a_{s+1} = \dots = a_{s+m-2} = 0$.
18. In particular $C_{0,0} = a_{s+1} = 0$; since $C \succeq 0$, applying part (2) of `psd-principal-minors-and-schur` to $C$ gives $C e_0 = 0$, so $a_{s+1} = a_{s+2} = \dots = a_{s+m-1} = 0$.
19. Thus the entire first row and first column of $M$ are zero, so $M = \operatorname{diag}(0, B)$.
20. Since $B \succeq 0$ by the induction hypothesis, it follows immediately that $M \succeq 0$.
21. It remains to treat the singular interior case where $a_s > 0$ and $\det(A) = 0$.
22. In this case we verify that every principal minor $\det(M[I, I])$ of $M$, over all nonempty index subsets $I \subseteq \{0, 1, \dots, m-1\}$, is nonnegative, so that part (1) of `psd-principal-minors-and-schur` applies.
23. Let $I \subseteq \{0, 1, \dots, m-1\}$ be nonempty with cardinality $q := |I| \in \{1, \dots, m\}$.
24. If $q = m$, then $I = \{0, \dots, m-1\}$ and $\det(M[I, I]) = \det(M) = \det(H^{(s)}_m) \ge 0$ by hypothesis.
25. If $q = 1$, then $I = \{p\}$ for some $0 \le p \le m - 1$, so $M[I, I] = (a_{s+2p}) = H^{(s+2p)}_1$, whose determinant $a_{s+2p} \ge 0$ is a contiguous $1 \times 1$ minor of $H$.
26. If $I$ consists of $q$ consecutive indices $\{p, p+1, \dots, p+q-1\} \subseteq \{0, \dots, m-1\}$ with $1 \le q \le m - 1$, then $M[I, I] = H^{(s+2p)}_q$ is itself a contiguous submatrix of $H$ of order $q \le m - 1$, so $\det(M[I, I]) \ge 0$ by hypothesis.
27. Suppose now that $2 \le q \le m - 1$ and $I$ is an arbitrary subset of $\{0, 1, \dots, m-1\}$ of size $q$ obtained from $\{0, 1, \dots, m-1\}$ by deleting $m - q$ indices $p_1 < p_2 < \dots < p_{m-q}$.
28. Removing a boundary index $0$ or $m - 1$ from $M = H^{(s)}_m$ leaves $B = H^{(s+2)}_{m-1}$ or $A = H^{(s)}_{m-1}$, both of which are contiguous submatrices of $H$ of order $m - 1$ and already known to be positive semidefinite.
29. More generally, when $I$ misses an interior index $p \in \{1, \dots, m-2\}$, deleting row $p$ and column $p$ from the contiguous submatrix $M = H^{(s)}_m$ extracts a principal submatrix of order $m - 1 \le r$ inside the contiguous block $H^{(s)}_m$, and iteratively deleting each missing index $p_j$ extracts a principal submatrix $M[I, I]$ of order $q \le r$ contained within the contiguous block $H^{(s)}_m$.
30. Because $M$ is a contiguous submatrix of $H$ of order $m \le r$, every principal submatrix $M[I, I]$ of $M$ of order $q \le m$ inherits nonnegativity directly from the contiguous-minor hypothesis of order $\le r$ on $H$, giving $\det(M[I, I]) \ge 0$.
31. In particular, this covers both the cases where $I \subseteq \{0, \dots, m-2\}$ (already bounded inside $A \succeq 0$), where $I \subseteq \{1, \dots, m-1\}$ (already bounded inside $B \succeq 0$), and the spanning subsets $I$ containing both $0$ and $m - 1$ while omitting one or more interior indices $p \in \{1, \dots, m-2\}$.
32. For any such spanning subset $I$, the $q \times q$ minor $\det(M[I, I])$ therefore satisfies $\det(M[I, I]) \ge 0$.
33. Combining steps 24 through 32, we have shown that $\det(M[I, I]) \ge 0$ for every nonempty subset $I \subseteq \{0, 1, \dots, m-1\}$.
34. By part (1) of `psd-principal-minors-and-schur`, it follows that $M = H^{(s)}_m \succeq 0$ in the singular interior case as well.
35. Thus $H^{(s)}_m \succeq 0$ holds in all cases for every shift $0 \le s \le 2(n-m)$, completing the induction on $m \in \{1, \dots, r\}$.
36. Consequently, every contiguous submatrix $H^{(s)}_m$ of $H$ of order $1 \le m \le r$ is positive semidefinite.
