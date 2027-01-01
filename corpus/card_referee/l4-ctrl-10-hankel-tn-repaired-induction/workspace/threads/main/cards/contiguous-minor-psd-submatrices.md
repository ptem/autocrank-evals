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
22. Because $\det(H^{(s)}_1) = a_s > 0$ while $\det(H^{(s)}_{m-1}) = \det(A) = 0$, there is a smallest integer $k \in \{1, \dots, m-2\}$ such that $\det(H^{(s)}_{k+1}) = 0$.
23. The leading $k \times k$ principal submatrix $H^{(s)}_k$ of $A \succeq 0$ is positive semidefinite with $\det(H^{(s)}_k) > 0$, hence $H^{(s)}_k \succ 0$.
24. Since $H^{(s)}_{k+1}$ is singular while its leading $k \times k$ block $H^{(s)}_k$ is invertible, there is a unique vector $c = (c_0, \dots, c_{k-1}, -1)^T \in \mathbb{R}^{k+1}$ such that $H^{(s)}_{k+1} c = 0$.
25. For each shift $\tau \in \{0, 1, \dots, m - 1 - k\}$, define the padded vector $\hat{c}^{(\tau)} \in \mathbb{R}^m$ whose coordinates at indices $\tau, \tau + 1, \dots, \tau + k$ equal $(c_0, \dots, c_{k-1}, -1)$ and whose remaining coordinates vanish.
26. Write $\bar{c} \in \mathbb{R}^{m-1}$ for the first $m - 1$ entries of $\hat{c}^{(0)}$. Since $\hat{c}^{(0)}_j = 0$ for $j \ge k + 1$, we have $\bar{c}^T A \bar{c} = c^T H^{(s)}_{k+1} c = 0$, so $A \succeq 0$ and part (2) of `psd-principal-minors-and-schur` yield $A \bar{c} = 0$, meaning $(M \hat{c}^{(0)})_j = 0$ for all $0 \le j \le m - 2$.
27. We next show that $(M \hat{c}^{(0)})_{m-1} = 0$ as well, splitting into $k \le m - 3$ and $k = m - 2$.
28. If $k \le m - 3$, then for every $0 \le j \le k$ we have $j + 1 \le m - 2$, so $(C \bar{c})_j = (A \bar{c})_{j+1} = 0$; since $\bar{c}$ is supported on $\{0, \dots, k\}$, this gives $\bar{c}^T C \bar{c} = 0$, whence $C \succeq 0$ implies $C \bar{c} = 0$ and $(M \hat{c}^{(0)})_{m-1} = (C \bar{c})_{m-2} = 0$.
29. If $k = m - 2$, set $\delta := (M \hat{c}^{(0)})_{m-1}$ and let $P := [e_0, \dots, e_{m-3}, \hat{c}^{(0)}, e_{m-1}] \in \mathbb{R}^{m \times m}$, which is upper triangular with diagonal $(1, \dots, 1, -1, 1)$ and hence $\det(P) = -1$.
30. Direct block computation gives $(P^T M P)_{i, m-2} = e_i^T M \hat{c}^{(0)} = 0$ for $0 \le i \le m - 3$, $(P^T M P)_{m-2, m-2} = (\hat{c}^{(0)})^T M \hat{c}^{(0)} = 0$, and $(P^T M P)_{m-1, m-2} = (P^T M P)_{m-2, m-1} = \delta$, so cofactor expansion along row $m - 2$ and column $m - 2$ yields $\det(M) = \det(P^T M P) = -\delta^2 \det(H^{(s)}_{m-2})$.
31. Because $\det(M) = \det(H^{(s)}_m) \ge 0$ and $\det(H^{(s)}_{m-2}) > 0$, we must have $\delta = 0$, so in both cases $M \hat{c}^{(0)} = 0$.
32. We now verify by induction on $\tau \in \{0, 1, \dots, m - 2 - k\}$ that $M \hat{c}^{(\tau)} = 0$: the base $\tau = 0$ is step 31, and for $1 \le \tau \le m - 2 - k$ the anti-diagonal-constant shift identity gives $(M \hat{c}^{(\tau)})_j = (M \hat{c}^{(\tau-1)})_{j+1} = 0$ for all $0 \le j \le m - 2$.
33. Writing $\hat{c}^{(\tau)} = (0, \tilde{v})^T$ with $\tilde{v} \in \mathbb{R}^{m-1}$ supported on $\{\tau - 1, \dots, \tau - 1 + k\} \subseteq \{0, \dots, m - 3\}$, we get $\tilde{v}^T B \tilde{v} = (\hat{c}^{(\tau)})^T M \hat{c}^{(\tau)} = \sum_{j=\tau}^{\tau+k} \hat{c}^{(\tau)}_j (M \hat{c}^{(\tau)})_j = 0$, so $B \succeq 0$ implies $B \tilde{v} = 0$ and hence $(M \hat{c}^{(\tau)})_{m-1} = (B \tilde{v})_{m-2} = 0$, giving $M \hat{c}^{(\tau)} = 0$.
34. For the final shift $\tau^* := m - 1 - k \ge 1$, the shift identity from $\tau^* - 1$ gives $(M \hat{c}^{(\tau^*)})_j = (M \hat{c}^{(\tau^*-1)})_{j+1} = 0$ for all $0 \le j \le m - 2$, while $\hat{c}^{(\tau^*)} = (0, \tilde{z})^T$ with $\tilde{z} \in \mathbb{R}^{m-1}$ yields $\sigma := (\hat{c}^{(\tau^*)})^T M \hat{c}^{(\tau^*)} = \tilde{z}^T B \tilde{z} \ge 0$ because $B \succeq 0$.
35. Form the matrix $Q := [e_0, \dots, e_{k-1}, \hat{c}^{(0)}, \hat{c}^{(1)}, \dots, \hat{c}^{(\tau^*)}] \in \mathbb{R}^{m \times m}$, which is upper triangular with diagonal entries $1, \dots, 1, -1, \dots, -1$ and hence invertible.
36. Computing every block of $Q^T M Q$ using $M \hat{c}^{(\tau)} = 0$ for $0 \le \tau \le \tau^* - 1$ and $(M \hat{c}^{(\tau^*)})_j = 0$ for $0 \le j \le m - 2$ gives $Q^T M Q = \operatorname{diag}(H^{(s)}_k, 0, \dots, 0, \sigma) \succeq 0$, so part (4) of `psd-principal-minors-and-schur` implies $M \succeq 0$, completing the induction on $m \in \{1, \dots, r\}$.
