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
22. Because $\det(G^{(s)}_1) = b_s > 0$ while $\det(G^{(s)}_{m-1}) = \det(D) = 0$, there is a smallest integer $k \in \{1, \dots, m-2\}$ such that $\det(G^{(s)}_{k+1}) = 0$.
23. The leading $k \times k$ principal submatrix $G^{(s)}_k$ of $D \succeq 0$ is positive semidefinite with $\det(G^{(s)}_k) > 0$, hence $G^{(s)}_k \succ 0$.
24. Since $G^{(s)}_{k+1}$ is singular while its leading $k \times k$ block $G^{(s)}_k$ is invertible, there is a unique vector $c = (c_0, \dots, c_{k-1}, -1)^T \in \mathbb{R}^{k+1}$ such that $G^{(s)}_{k+1} c = 0$.
25. For each shift $\nu \in \{0, 1, \dots, m - 1 - k\}$, define the padded vector $\hat{c}^{(\nu)} \in \mathbb{R}^m$ whose coordinates at indices $\nu, \nu + 1, \dots, \nu + k$ equal $(c_0, \dots, c_{k-1}, -1)$ and whose remaining coordinates vanish.
26. Write $\bar{c} \in \mathbb{R}^{m-1}$ for the first $m - 1$ entries of $\hat{c}^{(0)}$. Since $\hat{c}^{(0)}_j = 0$ for $j \ge k + 1$, we have $\bar{c}^T D \bar{c} = c^T G^{(s)}_{k+1} c = 0$, so $D \succeq 0$ and part (2) of `psd-principal-minors-and-schur` yield $D \bar{c} = 0$, meaning $(S \hat{c}^{(0)})_j = 0$ for all $0 \le j \le m - 2$.
27. We next show that $(S \hat{c}^{(0)})_{m-1} = 0$ as well, splitting into $k \le m - 3$ and $k = m - 2$.
28. If $k \le m - 3$, then for every $0 \le j \le k$ we have $j + 1 \le m - 2$, so $(F \bar{c})_j = (D \bar{c})_{j+1} = 0$; since $\bar{c}$ is supported on $\{0, \dots, k\}$, this gives $\bar{c}^T F \bar{c} = 0$, whence $F \succeq 0$ implies $F \bar{c} = 0$ and $(S \hat{c}^{(0)})_{m-1} = (F \bar{c})_{m-2} = 0$.
29. If $k = m - 2$, set $\delta := (S \hat{c}^{(0)})_{m-1}$ and let $P := [e_0, \dots, e_{m-3}, \hat{c}^{(0)}, e_{m-1}] \in \mathbb{R}^{m \times m}$, which is upper triangular with diagonal $(1, \dots, 1, -1, 1)$ and hence $\det(P) = -1$.
30. Direct block computation gives $(P^T S P)_{i, m-2} = e_i^T S \hat{c}^{(0)} = 0$ for $0 \le i \le m - 3$, $(P^T S P)_{m-2, m-2} = (\hat{c}^{(0)})^T S \hat{c}^{(0)} = 0$, and $(P^T S P)_{m-1, m-2} = (P^T S P)_{m-2, m-1} = \delta$, so cofactor expansion along row $m - 2$ and column $m - 2$ yields $\det(S) = \det(P^T S P) = -\delta^2 \det(G^{(s)}_{m-2})$.
31. Because $\det(S) = \det(G^{(s)}_m) \ge 0$ and $\det(G^{(s)}_{m-2}) > 0$, we must have $\delta = 0$, so in both cases $S \hat{c}^{(0)} = 0$.
32. We now verify by induction on $\nu \in \{0, 1, \dots, m - 2 - k\}$ that $S \hat{c}^{(\nu)} = 0$: the base $\nu = 0$ is step 31, and for $1 \le \nu \le m - 2 - k$ the anti-diagonal-constant shift identity gives $(S \hat{c}^{(\nu)})_j = (S \hat{c}^{(\nu-1)})_{j+1} = 0$ for all $0 \le j \le m - 2$.
33. Writing $\hat{c}^{(\nu)} = (0, \tilde{v})^T$ with $\tilde{v} \in \mathbb{R}^{m-1}$ supported on $\{\nu - 1, \dots, \nu - 1 + k\} \subseteq \{0, \dots, m - 3\}$, we get $\tilde{v}^T E \tilde{v} = (\hat{c}^{(\nu)})^T S \hat{c}^{(\nu)} = \sum_{j=\nu}^{\nu+k} \hat{c}^{(\nu)}_j (S \hat{c}^{(\nu)})_j = 0$, so $E \succeq 0$ implies $E \tilde{v} = 0$ and hence $(S \hat{c}^{(\nu)})_{m-1} = (E \tilde{v})_{m-2} = 0$, giving $S \hat{c}^{(\nu)} = 0$.
34. For the final shift $\nu^* := m - 1 - k \ge 1$, the shift identity from $\nu^* - 1$ gives $(S \hat{c}^{(\nu^*)})_j = (S \hat{c}^{(\nu^*-1)})_{j+1} = 0$ for all $0 \le j \le m - 2$, while $\hat{c}^{(\nu^*)} = (0, \tilde{z})^T$ with $\tilde{z} \in \mathbb{R}^{m-1}$ yields $\omega := (\hat{c}^{(\nu^*)})^T S \hat{c}^{(\nu^*)} = \tilde{z}^T E \tilde{z} \ge 0$ because $E \succeq 0$.
35. Form the matrix $Q := [e_0, \dots, e_{k-1}, \hat{c}^{(0)}, \hat{c}^{(1)}, \dots, \hat{c}^{(\nu^*)}] \in \mathbb{R}^{m \times m}$, which is upper triangular with diagonal entries $1, \dots, 1, -1, \dots, -1$ and hence invertible.
36. Computing every block of $Q^T S Q$ using $S \hat{c}^{(\nu)} = 0$ for $0 \le \nu \le \nu^* - 1$ and $(S \hat{c}^{(\nu^*)})_j = 0$ for $0 \le j \le m - 2$ gives $Q^T S Q = \operatorname{diag}(G^{(s)}_k, 0, \dots, 0, \omega) \succeq 0$, so part (4) of `psd-principal-minors-and-schur` implies $S \succeq 0$, completing the induction on $m \in \{1, \dots, d\}$.
