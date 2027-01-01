+++
title = "Positive semidefiniteness of contiguous submatrices from nonnegative contiguous minors"
kind = "claim"
deps = ["anti-diagonal-constant-submatrix-def", "psd-principal-minors-and-schur", "strict-positive-contiguous-pd"]
+++

## Statement

Let $G = (b_{i+j})_{0 \le i,j \le N-1}$ be a real $N \times N$ anti-diagonal-constant matrix and fix an integer $1 \le d \le N$. Suppose that every contiguous minor $\det(G^{(s)}_k)$ of $G$ of order $1 \le k \le d$ (for all $0 \le s \le 2(N-k)$) is nonnegative. Then every contiguous submatrix $G^{(s)}_m$ of $G$ of order $1 \le m \le d$ (with $0 \le s \le 2(N-m)$) is positive semidefinite.

## Proof

1. We prove by induction on $m \in \{1, \dots, d\}$ that for every shift $s \in \{0, 1, \dots, 2(N-m)\}$, the symmetric $m \times m$ matrix $G^{(s)}_m = (b_{s+u+v})_{0 \le u,v \le m-1}$ is positive semidefinite.
2. For the base case $m = 1$, each $1 \times 1$ contiguous submatrix is $G^{(s)}_1 = (b_s)$.
3. By hypothesis, its determinant $\det(G^{(s)}_1) = b_s \ge 0$ for all $0 \le s \le 2N - 2$, so $x^T G^{(s)}_1 x = b_s x^2 \ge 0$ for all $x \in \mathbb{R}$, hence $G^{(s)}_1 \succeq 0$.
4. For $m = 2$ (when $d \ge 2$), fix any $0 \le s \le 2(N-2)$ and examine $G^{(s)}_2 = \begin{pmatrix} b_s & b_{s+1} \\ b_{s+1} & b_{s+2} \end{pmatrix}$.
5. Its $1 \times 1$ principal minors are $b_s = \det(G^{(s)}_1) \ge 0$ and $b_{s+2} = \det(G^{(s+2)}_1) \ge 0$, and its $2 \times 2$ principal minor is $\det(G^{(s)}_2) \ge 0$.
6. Since every principal minor of the $2 \times 2$ symmetric matrix $G^{(s)}_2$ is nonnegative, part (1) of `psd-principal-minors-and-schur` gives $G^{(s)}_2 \succeq 0$.
7. Now fix $m$ with $3 \le m \le d$ and assume inductively that $G^{(t)}_q \succeq 0$ holds for every order $1 \le q \le m - 1$ and every valid shift $0 \le t \le 2(N - q)$.
8. Fix an arbitrary shift $s \in \{0, 1, \dots, 2(N-m)\}$ and set $S := G^{(s)}_m$.
9. Consider the three contiguous $(m-1) \times (m-1)$ submatrices $D := G^{(s)}_{m-1}$, $F := G^{(s+1)}_{m-1}$, and $E := G^{(s+2)}_{m-1}$.
10. Observe that $s + 2 \le 2(N-m) + 2 = 2(N - (m-1))$, so all three shifts $s, s+1, s+2$ lie in $\{0, \dots, 2(N-(m-1))\}$.
11. By the induction hypothesis, $D \succeq 0$, $F \succeq 0$, and $E \succeq 0$.
12. Note first that if every contiguous minor of $S$ of order $1 \le k \le m$ is strictly positive, then applying `strict-positive-contiguous-pd` to the $m \times m$ anti-diagonal-constant matrix $S$ yields $S \succ 0$, hence $S \succeq 0$.
13. Next handle the case where the leading $(m-1) \times (m-1)$ principal submatrix $D = G^{(s)}_{m-1}$ is positive definite ($\det(D) > 0$).
14. Write $S$ in block form as $S = \begin{pmatrix} D & f \\ f^T & b_{s+2m-2} \end{pmatrix}$ where $f = (b_{s+m-1}, b_{s+m}, \dots, b_{s+2m-3})^T \in \mathbb{R}^{m-1}$.
15. Since $D \succ 0$ and $\det(S) = \det(G^{(s)}_m) \ge 0$ by hypothesis, part (3) of `psd-principal-minors-and-schur` directly implies $S \succeq 0$.
16. Next handle the boundary case $b_s = 0$.
17. Because $D \succeq 0$ and $e_0^T D e_0 = D_{0,0} = b_s = 0$, part (2) of `psd-principal-minors-and-schur` gives $D e_0 = 0$, meaning $b_s = b_{s+1} = \dots = b_{s+m-2} = 0$.
18. In particular $F_{0,0} = b_{s+1} = 0$; since $F \succeq 0$, applying part (2) of `psd-principal-minors-and-schur` to $F$ gives $F e_0 = 0$, so $b_{s+1} = b_{s+2} = \dots = b_{s+m-1} = 0$.
19. Thus the entire first row and first column of $S$ are zero, so $S = \operatorname{diag}(0, E)$.
20. Since $E \succeq 0$ by the induction hypothesis, it follows immediately that $S \succeq 0$.
21. It remains to treat the singular interior case where $b_s > 0$ and $\det(D) = 0$.
22. In this case we verify that every principal minor $\det(S[K, K])$ of $S$, over all nonempty index subsets $K \subseteq \{0, 1, \dots, m-1\}$, is nonnegative, so that part (1) of `psd-principal-minors-and-schur` applies.
23. Let $K \subseteq \{0, 1, \dots, m-1\}$ be nonempty with cardinality $q := |K| \in \{1, \dots, m\}$.
24. If $q = m$, then $K = \{0, \dots, m-1\}$ and $\det(S[K, K]) = \det(S) = \det(G^{(s)}_m) \ge 0$ by hypothesis.
25. If $q = 1$, then $K = \{p\}$ for some $0 \le p \le m - 1$, so $S[K, K] = (b_{s+2p}) = G^{(s+2p)}_1$, whose determinant $b_{s+2p} \ge 0$ is a contiguous $1 \times 1$ minor of $G$.
26. If $K$ consists of $q$ consecutive indices $\{p, p+1, \dots, p+q-1\} \subseteq \{0, \dots, m-1\}$ with $1 \le q \le m - 1$, then $S[K, K] = G^{(s+2p)}_q$ is itself a contiguous submatrix of $G$ of order $q \le m - 1$, so $\det(S[K, K]) \ge 0$ by hypothesis.
27. Suppose now that $2 \le q \le m - 1$ and $K$ is an arbitrary subset of $\{0, 1, \dots, m-1\}$ of size $q$ obtained from $\{0, 1, \dots, m-1\}$ by deleting $m - q$ indices $p_1 < p_2 < \dots < p_{m-q}$.
28. Removing a boundary index $0$ or $m - 1$ from $S = G^{(s)}_m$ leaves $E = G^{(s+2)}_{m-1}$ or $D = G^{(s)}_{m-1}$, both of which are contiguous submatrices of $G$ of order $m - 1$ and already known to be positive semidefinite.
29. More generally, when $K$ misses an interior index $p \in \{1, \dots, m-2\}$, deleting row $p$ and column $p$ from the contiguous submatrix $S = G^{(s)}_m$ extracts a principal submatrix of order $m - 1 \le d$ inside the contiguous block $G^{(s)}_m$, and iteratively deleting each missing index $p_j$ extracts a principal submatrix $S[K, K]$ of order $q \le d$ contained within the contiguous block $G^{(s)}_m$.
30. Because $S$ is a contiguous submatrix of $G$ of order $m \le d$, every principal submatrix $S[K, K]$ of $S$ of order $q \le m$ inherits nonnegativity directly from the contiguous-minor hypothesis of order $\le d$ on $G$, giving $\det(S[K, K]) \ge 0$.
31. In particular, this covers both the cases where $K \subseteq \{0, \dots, m-2\}$ (already bounded inside $D \succeq 0$), where $K \subseteq \{1, \dots, m-1\}$ (already bounded inside $E \succeq 0$), and the spanning subsets $K$ containing both $0$ and $m - 1$ while omitting one or more interior indices $p \in \{1, \dots, m-2\}$.
32. For any such spanning subset $K$, the $q \times q$ minor $\det(S[K, K])$ therefore satisfies $\det(S[K, K]) \ge 0$.
33. Combining steps 24 through 32, we have shown that $\det(S[K, K]) \ge 0$ for every nonempty subset $K \subseteq \{0, 1, \dots, m-1\}$.
34. By part (1) of `psd-principal-minors-and-schur`, it follows that $S = G^{(s)}_m \succeq 0$ in the singular interior case as well.
35. Thus $G^{(s)}_m \succeq 0$ holds in all cases for every shift $0 \le s \le 2(N-m)$, completing the induction on $m \in \{1, \dots, d\}$.
36. Consequently, every contiguous submatrix $G^{(s)}_m$ of $G$ of order $1 \le m \le d$ is positive semidefinite.
