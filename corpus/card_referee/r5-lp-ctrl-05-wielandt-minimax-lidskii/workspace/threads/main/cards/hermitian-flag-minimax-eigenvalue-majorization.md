+++
title = "Flag minimax characterization of partial eigenvalue sums and additive eigenvalue majorization for Hermitian matrices"
kind = "claim"

[[checks]]
id = "check-flag-minimax-majorization"
kind = "falsification"
path = "checks/check-flag-minimax-majorization.py"
desc = "Verify both directions of flag minimax (canonical lower bound and non-canonical flag upper bound) and exact additive eigenvalue majorization"
+++

## Statement

Let $A, B \in \mathbb{C}^{n \times n}$ ($n \ge 1$) be Hermitian matrices with eigenvalues ordered $\lambda_1(\cdot) \ge \lambda_2(\cdot) \ge \dots \ge \lambda_n(\cdot)$. Then: (i) for every $1 \le k \le n$ and every strictly increasing tuple $1 \le i_1 < i_2 < \dots < i_k \le n$, $\sum_{r=1}^k \lambda_{i_r}(A) = \max_{M_1 \subset \dots \subset M_k,\; \dim M_r = i_r} \min_{x_r \in M_r,\; \langle x_r, x_s \rangle = \delta_{rs}} \sum_{r=1}^k \langle A x_r, x_r \rangle$; and (ii) consequently, $\sum_{r=1}^k \lambda_{i_r}(A + B) \le \sum_{r=1}^k \lambda_{i_r}(A) + \sum_{r=1}^k \lambda_r(B)$ for every $1 \le i_1 < \dots < i_k \le n$ (equivalently $\lambda(A + B) - \lambda(A) \prec \lambda(B)$).

## Proof

Stage 1 (Hermitian spectral decomposition, hyperplane interlacing, and Abel summation).
1. Let $A, B \in \mathbb{C}^{n \times n}$ ($n \ge 1$) be Hermitian, with eigenvalues $\lambda_1(M) \ge \dots \ge \lambda_n(M)$.
2. Equip $\mathbb{C}^n$ with $\langle x, y \rangle := \sum_{j=1}^n x_j \overline{y_j}$ (so $\langle A x, x \rangle \in \mathbb{R}$).
3. Pick an orthonormal eigenbasis $e_1, \dots, e_n$ of $A$ with $A e_j = \lambda_j(A) e_j$.
4. Fix $1 \le k \le n$ and strictly increasing indices $1 \le i_1 < \dots < i_k \le n$.
5. Recall the $k = 1$ variational formula for Hermitian $M$ on $d$-dimensional $V$ ($1 \le r \le d$):
6. $\lambda_r(M) = \max_{\dim U = r} \min_{x \in U,\; \|x\| = 1} \langle M x, x \rangle = \min_{\dim W = d - r + 1} \max_{x \in W,\; \|x\| = 1} \langle M x, x \rangle$.
7. Proof of line 6: $U^* = \operatorname{span}\{v_1, \dots, v_r\}$ gives $\min \ge \lambda_r$; any $\dim U = r$ meets $\operatorname{span}\{v_r, \dots, v_d\}$ nontrivially (dim $\ge 1$), giving $\min \le \lambda_r$.
8. Hyperplane interlacing: let $H \subset V$ have $\dim H = d - 1$ ($d \ge 2$) and set $M_H := P_H M|_H$.
9. Then $M_H$ is Hermitian on $H$ with $\langle M_H x, x \rangle = \langle M x, x \rangle$ for all $x \in H$.
10. Since every $r$-dim $U \subseteq H$ lies in $V$, line 6 yields ($1 \le r \le d - 1$):
11. $\lambda_r(M_H) = \max_{U \subseteq H,\; \dim U = r} \min_{x \in U,\; \|x\| = 1} \langle M x, x \rangle \le \lambda_r(M)$.
12. Applying line 11 to $-M$ gives $-\lambda_{d - r}(M_H) = \lambda_r(-M_H) \le \lambda_r(-M) = -\lambda_{d - r + 1}(M)$.
13. Setting $s := d - r$ gives $\lambda_s(M_H) \ge \lambda_{s+1}(M)$; combined with line 11:
14. $\lambda_1(M) \ge \lambda_1(M_H) \ge \lambda_2(M) \ge \dots \ge \lambda_{d-1}(M_H) \ge \lambda_d(M)$.
15. Lemma (Abel Summation): let $\alpha_1 \ge \dots \ge \alpha_m$ and $p_j, q_j \in \mathbb{R}$ satisfy:
16. $\sum_{j=1}^s p_j \ge \sum_{j=1}^s q_j$ ($1 \le s < m$) and $\sum_{j=1}^m p_j = \sum_{j=1}^m q_j$.
17. Then $\sum_{j=1}^m p_j \alpha_j \ge \sum_{j=1}^m q_j \alpha_j$.
18. Proof: set $D_s := \sum_{j=1}^s (p_j - q_j)$ ($D_0 = D_m = 0$, $D_s \ge 0$).
19. Then $\sum_{j=1}^m (p_j - q_j) \alpha_j = \sum_{s=1}^{m-1} D_s (\alpha_s - \alpha_{s+1}) + D_m \alpha_m - D_0 \alpha_1 \ge 0$.
20. Every term is nonnegative since $D_s \ge 0$ and $\alpha_s \ge \alpha_{s+1}$, proving line 17.
21. Top-$k$ trace bound: for Hermitian $B$ (eigenbasis $f_1, \dots, f_n$) and ANY orthonormal $x_1, \dots, x_k \in \mathbb{C}^n$:
22. Set $p_j := \sum_{r=1}^k |\langle x_r, f_j \rangle|^2$.
23. By Bessel's inequality, $0 \le p_j \le \|f_j\|^2 = 1$ for all $j$, and $\sum_{j=1}^n p_j = \sum_{r=1}^k \|x_r\|^2 = k$.
24. With $q_j := \mathbf{1}_{j \le k}$, $\sum_{j=1}^s q_j = \min(s, k) \ge \sum_{j=1}^s p_j$ for all $s$ and $\sum q_j = k$.
25. Line 17 (with $q, p$) gives $\sum_{r=1}^k \langle B x_r, x_r \rangle = \sum_{j=1}^n p_j \lambda_j(B) \le \sum_{r=1}^k \lambda_r(B)$.
Stage 2 (Part (i) lower bound on the canonical eigenflag $M_r^*$).
26. Set $M_r^* := \operatorname{span}\{e_1, \dots, e_{i_r}\}$ ($1 \le r \le k$), so $M_1^* \subset \dots \subset M_k^*$ with $\dim M_r^* = i_r$.
27. Let $x_1, \dots, x_k$ be ANY orthonormal tuple with $x_r \in M_r^*$ ($1 \le r \le k$).
28. Expand $x_r = \sum_{j=1}^{i_r} c_{r, j} e_j$ ($c_{r, j} = \langle x_r, e_j \rangle$, $c_{r, j} = 0$ for $j > i_r$).
29. Then $\sum_{j=1}^{i_r} |c_{r, j}|^2 = 1$ and $\langle A x_r, x_r \rangle = \sum_{j=1}^{i_r} |c_{r, j}|^2 \lambda_j(A)$.
30. For $1 \le j \le i_k$, set $p_j := \sum_{r=1}^k |c_{r, j}|^2 \ge 0$.
31. Summing over $r$ gives $\sum_{r=1}^k \langle A x_r, x_r \rangle = \sum_{j=1}^{i_k} p_j \lambda_j(A)$ and $\sum_{j=1}^{i_k} p_j = k$.
32. Define $q_j := 1$ if $j \in \{i_1, \dots, i_k\}$ and $0$ otherwise ($1 \le j \le i_k$).
33. Clearly $\sum_{j=1}^{i_k} q_j = k = \sum_{j=1}^{i_k} p_j$ and $\sum_{j=1}^{i_k} q_j \lambda_j(A) = \sum_{r=1}^k \lambda_{i_r}(A)$.
34. Check $\sum_{j=1}^s p_j \ge \sum_{j=1}^s q_j$ for every $1 \le s \le i_k$:
35. Let $t := \sum_{j=1}^s q_j = |\{r : i_r \le s\}| \in \{0, \dots, k\}$.
36. If $t = 0$, $\sum_{j=1}^s p_j \ge 0 = t$ trivially.
37. If $t \ge 1$, then $i_1 < \dots < i_t \le s$, so $x_r \in M_r^* \subseteq \operatorname{span}\{e_1, \dots, e_s\}$ for all $1 \le r \le t$.
38. Thus $\sum_{j=1}^s |c_{r, j}|^2 = \|x_r\|^2 = 1$ for every $1 \le r \le t$.
39. Hence $\sum_{j=1}^s p_j = \sum_{r=1}^k \sum_{j=1}^s |c_{r, j}|^2 \ge \sum_{r=1}^t 1 = t = \sum_{j=1}^s q_j$!
40. By line 17 with $\alpha_j = \lambda_j(A)$ ($1 \le j \le i_k$):
41. $\sum_{r=1}^k \langle A x_r, x_r \rangle = \sum_{j=1}^{i_k} p_j \lambda_j(A) \ge \sum_{j=1}^{i_k} q_j \lambda_j(A) = \sum_{r=1}^k \lambda_{i_r}(A)$.
42. Choosing $x_r := e_{i_r} \in M_r^*$ achieves equality $\sum_{r=1}^k \langle A e_{i_r}, e_{i_r} \rangle = \sum_{r=1}^k \lambda_{i_r}(A)$.
43. Thus $\min_{x_r \in M_r^* \text{ o.n.}} \sum_{r=1}^k \langle A x_r, x_r \rangle = \sum_{r=1}^k \lambda_{i_r}(A)$.
44. Therefore $\max_{\text{flags}} \min_{x_r \in M_r \text{ o.n.}} \sum_{r=1}^k \langle A x_r, x_r \rangle \ge \sum_{r=1}^k \lambda_{i_r}(A)$.
Stage 3 (Part (i) upper bound by unified induction on $d := n - k \ge 0$).
45. Claim: for any $n$-dim space $V$, Hermitian $A$, $1 \le i_1 < \dots < i_k \le n$, and flag $M_1 \subset \dots \subset M_k$ ($\dim M_r = i_r$), there exist orthonormal $x_r \in M_r$ with $\sum_{r=1}^k \langle A x_r, x_r \rangle \le \sum_{r=1}^k \lambda_{i_r}(A)$.
46. Proceed by induction on $d := n - k \ge 0$.
47. Base $d = 0$ ($k = n$): then $(i_1, \dots, i_n) = (1, \dots, n)$ and $M_n = V$.
48. Pick unit $x_1 \in M_1$ and inductively unit $x_r \in M_r \cap M_{r-1}^\perp$ ($2 \le r \le n$, dim $= 1$).
49. Then $\{x_1, \dots, x_n\}$ is an orthonormal basis of $V$ with $x_r \in M_r$.
50. Unitary invariance of trace gives $\sum_{r=1}^n \langle A x_r, x_r \rangle = \operatorname{tr}(A) = \sum_{r=1}^n \lambda_r(A)$, proving $d = 0$.
51. Inductive step: let $d = n - k \ge 1$ ($k < n$) and assume line 45 holds for $(n - 1)$-dim spaces and $k$ indices.
52. Let $e_1, \dots, e_n$ be an orthonormal eigenbasis of $A$ ($A e_j = \lambda_j(A) e_j$).
53. Since $k < n$, let $m := \max(\{1, \dots, n\} \setminus \{i_1, \dots, i_k\}) \in \{1, \dots, n\}$ be the largest omitted index.
54. Set $p := |\{r : i_r < m\}| \in \{0, \dots, k\}$.
55. By maximality of $m$, $i_1 < \dots < i_p < m$, and (if $p < k$) $i_{p+1} = m + 1, \dots, i_k = n$.
56. Set $M_0 := \{0\}$ ($i_0 := 0$), $E_1 := \operatorname{span}\{e_1, \dots, e_m\}$, $E_2 := \operatorname{span}\{e_{m+1}, \dots, e_n\}$ ($E_2 = \{0\}$ if $m = n$).
57. Check $\dim(M_p^\perp \cap E_1) \ge (n - i_p) + m - n = m - i_p \ge 1$ (since $i_p < m$).
58. Pick a unit vector $u \in M_p^\perp \cap E_1$, and define the $(n - 1)$-dim hyperplane $H := u^\perp \subset V$.
59. Since $u \in M_p^\perp$, we have $M_1 \subset \dots \subset M_p \subseteq H$.
60. Since $u \in E_1 = E_2^\perp$, we have $E_2 \subseteq H$, giving orthogonal splitting $H = H_0 \oplus E_2$ with $H_0 := u^\perp \cap E_1$ ($\dim H_0 = m - 1$).
61. Analyze $A_H := P_H A|_H$ on $H = H_0 \oplus E_2$:
62. For $w \in E_2$, $A w \in E_2 \subseteq H$, so $A_H w = A w \in E_2$.
63. For $v \in H_0 \subseteq E_1$, $A v \in E_1$ and $u \in E_1$, so $A_H v = A v - \langle A v, u \rangle u \in E_1 \cap u^\perp = H_0$.
64. Thus $A_H$ is block-diagonal on $H_0 \oplus E_2$!
65. On $E_2$ (if $m < n$), $A_H|_{E_2}$ has eigenvalues $\lambda_{m+1}(A) \ge \dots \ge \lambda_n(A)$.
66. On $H_0 \subset E_1$ (if $m \ge 2$), line 14 on $A|_{E_1}$ gives eigenvalues $\mu_1 \ge \dots \ge \mu_{m-1}$ obeying:
67. $\lambda_1(A) \ge \mu_1 \ge \lambda_2(A) \ge \dots \ge \mu_{m-1} \ge \lambda_m(A) \ge \lambda_{m+1}(A)$.
68. Because $\mu_{m-1} \ge \lambda_{m+1}(A)$, concatenating both blocks is already sorted!
69. Hence $\lambda_j(A_H) = \mu_j \le \lambda_j(A)$ ($1 \le j < m$) and $\lambda_j(A_H) = \lambda_{j+1}(A)$ ($m \le j \le n - 1$).
70. Define reduced dimensions $j_r := i_r$ ($r \le p$) and $j_r := i_r - 1$ ($r > p$).
71. By line 55, $1 \le j_1 < \dots < j_p < m = j_{p+1} < \dots < j_k = n - 1$ is strictly increasing.
72. Set $M'_r := M_r \subseteq H$ for $1 \le r \le p$ (and $M'_0 := \{0\}$).
73. For $r > p$, $\dim(M_r \cap H) \ge i_r + (n - 1) - n = i_r - 1 = j_r$.
74. Inductively for $r = p + 1, \dots, k$: since $M'_{r-1} \subseteq M_{r-1} \cap H \subseteq M_r \cap H$ has $\dim M'_{r-1} = j_{r-1} < j_r \le \dim(M_r \cap H)$, extend $M'_{r-1}$ inside $M_r \cap H$ to a $j_r$-dim subspace $M'_r \subseteq M_r \cap H$.
75. Applying the inductive hypothesis (line 51) to $(A_H, H)$ and $M'_1 \subset \dots \subset M'_k$ gives orthonormal $x_r \in M'_r \subseteq M_r$ with:
76. $\sum_{r=1}^k \langle A x_r, x_r \rangle = \sum_{r=1}^k \langle A_H x_r, x_r \rangle \le \sum_{r=1}^k \lambda_{j_r}(A_H)$.
77. For $r \le p$, $j_r = i_r < m \implies \lambda_{j_r}(A_H) = \mu_{i_r} \le \lambda_{i_r}(A)$ (line 69).
78. For $r > p$, $j_r = i_r - 1 \ge m \implies \lambda_{j_r}(A_H) = \lambda_{j_r + 1}(A) = \lambda_{i_r}(A)$ (line 69).
79. Summing gives $\sum_{r=1}^k \langle A x_r, x_r \rangle \le \sum_{r=1}^k \lambda_{i_r}(A)$, closing the induction!
80. Compactness of $\{(x_1, \dots, x_k) \in \prod M_r : \langle x_r, x_s \rangle = \delta_{rs}\}$ ensures the inner minimum is attained.
81. Combining lines 44 and 79 proves Part (i):
82. $\sum_{r=1}^k \lambda_{i_r}(A) = \max_{M_1 \subset \dots \subset M_k,\; \dim M_r = i_r} \min_{x_r \in M_r \text{ o.n.}} \sum_{r=1}^k \langle A x_r, x_r \rangle$.
Stage 4 (Part (ii): additive eigenvalue majorization from Part (i)).
83. Fix Hermitian $A, B \in \mathbb{C}^{n \times n}$ and any $1 \le i_1 < \dots < i_k \le n$.
84. Since $A + B$ is Hermitian, let $M_1^* \subset \dots \subset M_k^*$ be the canonical eigenflag of $A + B$ ($\dim M_r^* = i_r$).
85. By line 43 applied to $A + B$, EVERY orthonormal tuple $x_r \in M_r^*$ satisfies:
86. $\sum_{r=1}^k \lambda_{i_r}(A + B) \le \sum_{r=1}^k \langle (A + B) x_r, x_r \rangle = \sum_{r=1}^k \langle A x_r, x_r \rangle + \sum_{r=1}^k \langle B x_r, x_r \rangle$.
87. Applying line 45 to $A$ on this SAME flag $M_1^* \subset \dots \subset M_k^*$ yields orthonormal $x_r \in M_r^*$ with:
88. $\sum_{r=1}^k \langle A x_r, x_r \rangle \le \sum_{r=1}^k \lambda_{i_r}(A)$.
89. Applying line 25 to $B$ on the exact same orthonormal tuple $x_1, \dots, x_k$ yields:
90. $\sum_{r=1}^k \langle B x_r, x_r \rangle \le \sum_{r=1}^k \lambda_r(B)$.
91. Substituting lines 88 and 90 into line 86 gives:
92. $\sum_{r=1}^k \lambda_{i_r}(A + B) \le \sum_{r=1}^k \lambda_{i_r}(A) + \sum_{r=1}^k \lambda_r(B)$!
93. Equivalently, setting $d := \lambda(A + B) - \lambda(A) \in \mathbb{R}^n$, $\sum_{r=1}^k d_{i_r} \le \sum_{r=1}^k \lambda_r(B)$ for all $k$-subsets.
94. Maximizing over all $k$-subsets yields $\sum_{r=1}^k d_r^\downarrow \le \sum_{r=1}^k \lambda_r(B)$ for $1 \le k < n$.
95. At $k = n$, $\sum_{r=1}^n d_r = \operatorname{tr}(A + B) - \operatorname{tr}(A) = \operatorname{tr}(B) = \sum_{r=1}^n \lambda_r(B)$.
96. Thus $\lambda(A + B) - \lambda(A) \prec \lambda(B)$, proving Part (ii)!
Stage 5 (Boundary cases $n = 1$, $k = 1$, $m = 1$, $m = n$, repeated spectra, and auxiliary checks).
97. Case $n = 1$: $k = 1, i_1 = 1$, $\lambda_1(A) = A_{11}$, and $\lambda_1(A + B) = \lambda_1(A) + \lambda_1(B)$.
98. Case $k = 1$: line 82 reduces to line 6, and line 92 gives $\lambda_i(A + B) \le \lambda_i(A) + \lambda_1(B)$.
99. Case $k = n$: trace additivity $\operatorname{tr}(A + B) = \operatorname{tr}(A) + \operatorname{tr}(B)$.
100. Edge case $m = 1$ ($i_r = r + 1$, $p = 0, k = n - 1$): $u = e_1$, $H = E_2$, $H_0 = \{0\}$, $A_H = A|_{E_2}$, giving $\lambda_r(A_H) = \lambda_{r+1}(A) = \lambda_{i_r}(A)$.
101. Edge case $m = n$ ($i_k < n$, $p = k$): $E_2 = \{0\}$, $H = H_0 \supseteq M_k$, $M'_r = M_r$, giving $\lambda_{i_r}(A_H) = \mu_{i_r} \le \lambda_{i_r}(A)$.
102. Repeated eigenvalues: line 3 still provides an orthonormal eigenbasis with weak ordering $\lambda_1 \ge \dots \ge \lambda_n$, and all steps use weak inequalities.
103. Commuting aligned $A, B$: equality holds in line 92 for $(1, \dots, k)$.
104. Nonemptiness in line 80: $\dim(M_r \cap \operatorname{span}\{x_1, \dots, x_{r-1}\}^\perp) \ge i_r - r + 1 \ge 1$.
105. Line 57: $\dim(W_1 \cap W_2) \ge \dim W_1 + \dim W_2 - n$.
106. Line 60: $u \in E_1 \setminus \{0\} \implies \dim(u^\perp \cap E_1) = m - 1$, $(m - 1) + (n - m) = n - 1$.
107. Line 63: $P_H(w) = w - \langle w, u \rangle u$ maps $E_1$ into $H_0$.
108. Line 62: $E_2$ is $A$-invariant inside $H$, so $P_H A|_{E_2} = A|_{E_2}$.
109. Line 73: $\dim(M_r \cap H) \ge i_r - 1 = j_r$ ($r > p$).
110. Line 74 ($r = p + 1$): $M'_p = M_p \subseteq M_{p+1} \cap H$ with $i_p < m = j_{p+1}$.
111. Line 74 ($r > p + 1$): $M'_{r-1} \subseteq M_r \cap H$ with $j_{r-1} < j_r \le \dim(M_r \cap H)$.
112. Line 23: extending $\{x_r\}$ to an ONB gives $p_j = \sum_{r=1}^k |\langle x_r, f_j \rangle|^2 \le 1$.
113. Line 23 sum: $\sum_{j=1}^n p_j = \sum_{r=1}^k \|x_r\|^2 = k$.
114. Line 24: $\sum_{j=1}^s p_j \le \min(s, k) = \sum_{j=1}^s q_j$.
115. Line 19: $\sum_{j=1}^m (D_j - D_{j-1}) \alpha_j = \sum_{s=1}^{m-1} D_s (\alpha_s - \alpha_{s+1}) + D_m \alpha_m - D_0 \alpha_1$.
116. Line 80: closed bounded nonempty subset of $(\mathbb{C}^n)^k$, continuous objective.
117. Line 94: $\max_{|I|=k} \sum_{i \in I} d_i = \sum_{r=1}^k d_r^\downarrow$.
118. Real symmetric $A, B \in \mathbb{R}^{n \times n}$: all steps hold verbatim over $\mathbb{R}$.
119. Shift/scale $A \mapsto c A + t I$ ($c > 0$): both sides of line 82 map by $x \mapsto c x + k t$.
120. Lower majorization via $(-A, -B)$: $\sum_{r=1}^k \lambda_{i_r}(A + B) \ge \sum_{r=1}^k (\lambda_{i_r}(A) + \lambda_{n - k + r}(B))$.
121. Line 12: eigenvalues of $-M$ are $-\lambda_d(M) \ge \dots \ge -\lambda_1(M)$.
122. Line 67 ($m = 1$): $H_0 = \{0\}$, spectrum is $(\lambda_2(A), \dots, \lambda_n(A))$.
123. Line 67 ($m = n$): $E_2 = \{0\}$, spectrum is $(\mu_1, \dots, \mu_{n-1})$ with $\mu_j \le \lambda_j(A)$.
124. Line 29: $\langle A x_r, x_r \rangle = \sum_{j=1}^{i_r} |c_{r, j}|^2 \lambda_j(A)$.
125. Line 42: $e_{i_1}, \dots, e_{i_k}$ are orthonormal with $e_{i_r} \in M_r^*$.
126. Line 48: $x_r \in M_r \cap M_{r-1}^\perp$ is orthogonal to $x_1, \dots, x_{r-1}$.
127. Line 50: $\sum \langle A x_r, x_r \rangle = \operatorname{tr}(U^* A U) = \operatorname{tr}(A)$.
128. Line 57 ($p = 0$): $M_0^\perp \cap E_1 = E_1$ has dimension $m \ge 1$.
129. Line 64: $H_0 \perp E_2$ are $A_H$-invariant, so $\sigma(A_H) = \sigma(A_H|_{H_0}) \sqcup \sigma(A_H|_{E_2})$.
130. Line 68: $\mu_{m-1} \ge \lambda_m(A) \ge \lambda_{m+1}(A)$ keeps the union sorted.
131. Line 71 at $p$: $j_p = i_p < m = i_{p+1} - 1 = j_{p+1}$.
132. Line 71 bound: $p < k \implies j_k = n - 1$; $p = k \implies m = n, j_k = i_k < n$.
133. Line 76: $x_r \in H \implies \langle A_H x_r, x_r \rangle = \langle A x_r, x_r \rangle$.
134. Line 77: $r \le p \implies j_r = i_r \le m - 1$.
135. Line 78: $r > p \implies j_r = i_r - 1 \in \{m, \dots, n - 1\}$.
136. Line 86: $A + B$ is Hermitian, so its eigenvalues are real.
137. Line 86: $\langle (A + B) x_r, x_r \rangle = \langle A x_r, x_r \rangle + \langle B x_r, x_r \rangle$.
138. Line 95: $\sum_{r=1}^n \lambda_r(M) = \operatorname{tr}(M)$.
139. Line 11 ($d = 2$): $\lambda_1(M) \ge \lambda_1(M_H) \ge \lambda_2(M)$.
140. Line 7: unit $x \in U \cap \operatorname{span}\{v_r, \dots, v_d\}$ satisfies $\langle M x, x \rangle \le \lambda_r(M)$.
141. Line 37: $i_r \le s \implies M_r^* \subseteq \operatorname{span}\{e_1, \dots, e_s\}$.
142. Line 39: $|c_{r, j}|^2 \ge 0$ makes dropping $r > t$ valid.
143. Line 41: Lemma 15 applies since $\lambda_1(A) \ge \dots \ge \lambda_{i_k}(A)$ and $\sum_{j=1}^s p_j \ge \sum_{j=1}^s q_j$.
144. Combining lines 82, 92, and 96 proves Parts (i) and (ii).
145. This completes the proof.
