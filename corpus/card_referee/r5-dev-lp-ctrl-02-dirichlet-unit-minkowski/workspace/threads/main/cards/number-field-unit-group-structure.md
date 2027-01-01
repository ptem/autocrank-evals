+++
title = "Structure and rank of the unit group of a number field"
kind = "claim"

[[checks]]
id = "check-number-field-units"
kind = "sanity"
path = "checks/check-number-field-units.py"
desc = "Verify torsion orders, embedding covolumes, unit ranks across all signature types, and asymmetric sign-pattern matrices"
+++

## Statement

Let $K / \mathbb{Q}$ be a number field of degree $n = r_1 + 2 r_2$ with $r_1$ real embeddings and $r_2$ conjugate pairs of non-real complex embeddings, and let $\mathcal{O}_K$ be its ring of integers. Then $\mathcal{O}_K^\times$ is finitely generated and isomorphic to $\mu(K) \times \mathbb{Z}^{r_1 + r_2 - 1}$, where $\mu(K)$ is the finite cyclic group of roots of unity in $K$.

## Proof

Stage 1 (Canonical embedding, lattice covolume, and log map).
1. Let $K / \mathbb{Q}$ be a number field of degree $n = r_1 + 2 r_2$ with integers $\mathcal{O}_K$ and units $\mathcal{O}_K^\times$.
2. List real embeddings $\rho_1, \dots, \rho_{r_1}$ and one complex embedding $\tau_1, \dots, \tau_{r_2}$ per conjugate pair.
3. Set $r := r_1 + r_2 \ge 1$, and define $\sigma : K \to \mathbb{R}^n$ by $(\rho_1(\alpha), \dots, \operatorname{Re}\tau_j(\alpha), \operatorname{Im}\tau_j(\alpha))$.
4. Fix a $\mathbb{Q}$-basis $\theta_1, \dots, \theta_n \in \mathcal{O}_K$; the trace pairing $\operatorname{Tr}_{K/\mathbb{Q}}(xy)$ is nondegenerate.
5. With dual basis $\theta_1^*, \dots, \theta_n^*$, $\bigoplus \mathbb{Z}\theta_j \subseteq \mathcal{O}_K \subseteq \bigoplus \mathbb{Z}\theta_j^*$, so $\mathcal{O}_K \cong \mathbb{Z}^n$.
6. Fix a $\mathbb{Z}$-basis $\omega_1, \dots, \omega_n$ of $\mathcal{O}_K$; let $B \in M_n(\mathbb{R})$ have rows $\sigma(\omega_i)$.
7. Let $M \in M_n(\mathbb{C})$ have $(i,\iota)$-entry $\iota(\omega_i)$ across $(\rho_1,\dots,\rho_{r_1},\tau_1,\bar{\tau}_1,\dots,\tau_{r_2},\bar{\tau}_{r_2})$.
8. Each complex pair relates to $(\operatorname{Re}\tau_j, \operatorname{Im}\tau_j)$ via $\begin{pmatrix} 1 & 1 \\ i & -i \end{pmatrix}$ of det $-2i$.
9. Thus $\det(M) = (-2i)^{r_2} \det(B)$ and $|\det(B)| = 2^{-r_2} \sqrt{|d_K|} > 0$, where $d_K = \det(M)^2 \in \mathbb{Z} \setminus \{0\}$.
10. Hence $\Lambda := \sigma(\mathcal{O}_K)$ is a full-rank discrete lattice in $\mathbb{R}^n$ with $\operatorname{covol}(\Lambda) = 2^{-r_2} \sqrt{|d_K|}$.
11. Set $n_k := 1$ for $1 \le k \le r_1$ and $n_k := 2$ for $r_1 < k \le r$, so $\sum_{k=1}^r n_k = n$.
12. Write $|\alpha|_k := |\rho_k(\alpha)|$ ($k \le r_1$) and $|\alpha|_k := |\tau_{k-r_1}(\alpha)|$ ($k > r_1$).
13. Then $|N_{K/\mathbb{Q}}(\alpha)| = \prod_{k=1}^r |\alpha|_k^{n_k}$ for every $\alpha \in K$.
14. Define the group homomorphism $L : K^\times \to \mathbb{R}^r$ by $L(\alpha) := (n_1 \ln|\alpha|_1, \dots, n_r \ln|\alpha|_r)$.
15. Multiplicativity of $|\cdot|_k$ yields $L(\alpha \beta) = L(\alpha) + L(\beta)$ for all $\alpha, \beta \in K^\times$.
16. For $u \in \mathcal{O}_K^\times$, both $N_{K/\mathbb{Q}}(u)$ and $N_{K/\mathbb{Q}}(u)^{-1}$ lie in $\mathbb{Z}$, forcing $|N_{K/\mathbb{Q}}(u)| = 1$.
17. Taking logs in line 13 gives $\sum_{k=1}^r L_k(u) = \ln|N_{K/\mathbb{Q}}(u)| = 0$ for every $u \in \mathcal{O}_K^\times$.
18. Thus $L(\mathcal{O}_K^\times)$ lies in the $(r - 1)$-dimensional hyperplane $H := \{y \in \mathbb{R}^r : \sum_{k=1}^r y_k = 0\}$.
19. Note the case $r = 1$ ($K = \mathbb{Q}$ or imaginary quadratic): here $H = \{0\}$ and $\mathcal{O}_K^\times = \ker(L|_{\mathcal{O}_K^\times})$.
Stage 2 (Finiteness of $\mu(K) = \ker(L|_{\mathcal{O}_K^\times})$ and discreteness of $\Gamma$).
20. For $R > 0$, set $S_R := \{\alpha \in \mathcal{O}_K : |\alpha|_k \le R \;\forall k\}$.
21. Every $\alpha \in S_R$ has $\sigma(\alpha) \in \Lambda \cap [-R, R]^n$.
22. Writing $\sigma(\alpha) = c^\top B \in [-R, R]^n$ ($c \in \mathbb{Z}^n$) bounds $c = \sigma(\alpha) B^{-1}$, so $\Lambda \cap [-R, R]^n$ is finite.
23. Since $\sigma$ is injective on $K$, $S_R$ is finite for every $R > 0$.
24. Now let $u \in \ker(L|_{\mathcal{O}_K^\times})$; then $n_k \ln|u|_k = 0$, so $|u|_k = 1$ for every $k$.
25. Consequently every power $u^m$ ($m \ge 1$) lies in $S_1$.
26. Since $S_1$ is finite (line 23), some $m_1 > m_2 \ge 1$ satisfy $u^{m_1} = u^{m_2}$, giving $u^{m_1 - m_2} = 1$.
27. Conversely, if $\zeta^m = 1$ ($m \ge 1$), then $\zeta, \zeta^{m-1} \in \mathcal{O}_K$ so $\zeta \in \mathcal{O}_K^\times$ and $|\zeta|_k = 1$, hence $L(\zeta) = 0$.
28. Therefore $\ker(L|_{\mathcal{O}_K^\times}) = \mu(K) \subseteq S_1$ is a finite subgroup of $K^\times$.
29. Every finite subgroup $G \le K^\times$ is cyclic: for each $d \mid |G|$, $X^d - 1$ has at most $d$ roots in $K$.
30. Thus $G$ has $0$ or $\phi(d)$ elements of exact order $d$; since $\sum_{d \mid |G|} \phi(d) = |G|$, an element of order $|G|$ exists.
31. Next prove $\Gamma := L(\mathcal{O}_K^\times)$ is discrete in $H$. Fix any box $B_M := [-M, M]^r$ ($M > 0$).
32. If $u \in \mathcal{O}_K^\times$ has $L(u) \in B_M$, then $n_k \ln|u|_k \le M$, so $|u|_k \le e^{M/n_k} \le e^M$.
33. Hence $u \in S_{e^M}$, which is finite by line 23; thus $\Gamma \cap B_M$ is finite and $\Gamma$ is discrete in $H$.
34. Choose a maximal $\mathbb{R}$-linearly independent subset $\{w_1, \dots, w_s\} \subset \Gamma$; clearly $0 \le s \le \dim H = r - 1$.
35. Then $\Gamma$ lies in $W := \bigoplus_{j=1}^s \mathbb{R} w_j$. Set $\Gamma_0 := \bigoplus_{j=1}^s \mathbb{Z} w_j$ and $P := \{\sum t_j w_j : 0 \le t_j < 1\}$.
36. Every $v \in \Gamma$ writes uniquely as $v = v_0 + p$ with $v_0 \in \Gamma_0$ and $p \in P \cap \Gamma$, so $[\Gamma : \Gamma_0] = |P \cap \Gamma|$.
37. Setting $M := \sum_{j=1}^s \|w_j\|_\infty$ gives $P \subseteq B_M$, so $P \cap \Gamma \subseteq \Gamma \cap B_M$ is finite (line 33); thus $m := [\Gamma : \Gamma_0] < \infty$.
38. Multiplying by $m > 0$ injects $\Gamma$ onto $m\Gamma \subseteq \Gamma_0 \cong \mathbb{Z}^s$.
39. Since $m \Gamma_0 \subseteq m \Gamma \subseteq \Gamma_0 \cong \mathbb{Z}^s$, every subgroup of $\mathbb{Z}^s$ is free abelian, giving $\Gamma \cong \mathbb{Z}^s$.
40. As $\Gamma \cong \mathcal{O}_K^\times / \mu(K)$ is free abelian, $1 \to \mu(K) \to \mathcal{O}_K^\times \xrightarrow{L} \Gamma \to 0$ splits.
41. Hence $\mathcal{O}_K^\times \cong \mu(K) \times \mathbb{Z}^s$ with $0 \le s \le r - 1$.
42. When $r = 1$, $s = 0$ and $\mathcal{O}_K^\times = \mu(K)$, finishing $r = 1$.
43. Assume henceforth $r \ge 2$; we prove $s = r - 1$ by building $r - 1$ independent vectors in $\Gamma$.
Stage 3 (Convex-body lattice bound and bounded-norm principal ideals).
44. Claim: if $C \subset \mathbb{R}^n$ is compact, convex, $-C = C$, and $\operatorname{vol}(C) > 2^n \operatorname{covol}(\Lambda)$, then $C$ meets $\Lambda \setminus \{0\}$.
45. Proof: set $U := \frac{1}{2} C$, so $\operatorname{vol}(U) = 2^{-n} \operatorname{vol}(C) > \operatorname{covol}(\Lambda)$.
46. Let $D := \{\sum_{j=1}^n t_j \sigma(\omega_j) : 0 \le t_j < 1\}$, so $\operatorname{vol}(D) = \operatorname{covol}(\Lambda)$ and $\mathbb{R}^n = \bigsqcup_{\lambda \in \Lambda} (D + \lambda)$.
47. The shifted measurable sets $A_\lambda := (U - \lambda) \cap D \subseteq D$ satisfy $\sum_\lambda \operatorname{vol}(A_\lambda) = \sum_\lambda \operatorname{vol}(U \cap (D+\lambda)) = \operatorname{vol}(U) > \operatorname{vol}(D)$.
48. Hence two distinct $A_{\lambda_1}, A_{\lambda_2}$ intersect, giving distinct $x, y \in U = \frac{1}{2} C$ with $x - y = \lambda_1 - \lambda_2 \in \Lambda \setminus \{0\}$.
49. Since $2x, -2y \in C$ and $C$ is convex, $x - y = \frac{1}{2}(2x) + \frac{1}{2}(-2y) \in C \cap (\Lambda \setminus \{0\})$.
50. For $c = (c_1, \dots, c_r) \in (0, \infty)^r$, define the compact convex symmetric cylinder:
51. $C(c) := \{(x_1, \dots, x_{r_1}, z_1, \dots, z_{r_2}) : |x_i| \le c_i,\; |z_j| \le c_{r_1 + j}\}$.
52. Real intervals $[-c_i, c_i]$ have length $2 c_i$; complex disks $|z_j| \le c_{r_1+j}$ have area $\pi c_{r_1+j}^2$.
53. Thus $\operatorname{vol}(C(c)) = 2^{r_1} \pi^{r_2} \prod_{k=1}^r c_k^{n_k}$ (including $r_1 = 0$ or $r_2 = 0$).
54. Meanwhile $2^n \operatorname{covol}(\Lambda) = 2^{r_1 + 2 r_2} \cdot 2^{-r_2} \sqrt{|d_K|} = 2^{r_1 + r_2} \sqrt{|d_K|}$ (line 10).
55. Hence $\operatorname{vol}(C(c)) > 2^n \operatorname{covol}(\Lambda)$ whenever $\prod_{k=1}^r c_k^{n_k} > (2/\pi)^{r_2} \sqrt{|d_K|}$.
56. Fix $M_K := (2/\pi)^{r_2} \sqrt{|d_K|} + 1 > (2/\pi)^{r_2} \sqrt{|d_K|}$.
57. For any $c \in (0, \infty)^r$ with $\prod c_k^{n_k} = M_K$, line 49 yields $\alpha \in \mathcal{O}_K \setminus \{0\}$ with $\sigma(\alpha) \in C(c)$.
58. Such $\alpha$ obeys $|\alpha|_k \le c_k$ for all $k$, so $|N_{K/\mathbb{Q}}(\alpha)| = \prod |\alpha|_k^{n_k} \le M_K$.
59. Next show $\mathcal{P}(M_K) := \{\alpha \mathcal{O}_K : \alpha \in \mathcal{O}_K \setminus \{0\},\; |N_{K/\mathbb{Q}}(\alpha)| \le M_K\}$ is finite.
60. Fix $1 \le m \le M_K$ and $\alpha \in \mathcal{O}_K$ with $|N_{K/\mathbb{Q}}(\alpha)| = m$.
61. Let $X^q + b_{q-1} X^{q-1} + \dots + b_0 \in \mathbb{Z}[X]$ ($b_0 \neq 0$) be the minimal polynomial of $\alpha$.
62. Then $N_{K/\mathbb{Q}}(\alpha) = ((-1)^q b_0)^{n/q}$ and $-b_0 / \alpha = \alpha^{q-1} + \dots + b_1 \in \mathcal{O}_K$.
63. Multiplying by $(-1)^{q-1}((-1)^q b_0)^{n/q - 1} \in \mathbb{Z}$ yields $N_{K/\mathbb{Q}}(\alpha) / \alpha \in \mathcal{O}_K$.
64. Therefore $m = \pm N_{K/\mathbb{Q}}(\alpha) \in \alpha \mathcal{O}_K$, so $m \mathcal{O}_K \subseteq \alpha \mathcal{O}_K$.
65. Since $\mathcal{O}_K \cong \mathbb{Z}^n$ (line 5), $\mathcal{O}_K / m \mathcal{O}_K \cong (\mathbb{Z} / m\mathbb{Z})^n$ has $m^n$ elements.
66. Ideals containing $m \mathcal{O}_K$ biject with ideals of the finite ring $\mathcal{O}_K / m \mathcal{O}_K$.
67. Summing over $1 \le m \le \lfloor M_K \rfloor$ proves $\mathcal{P}(M_K)$ is finite.
68. Also for $\alpha, \beta \in \mathcal{O}_K \setminus \{0\}$, $\alpha \mathcal{O}_K = \beta \mathcal{O}_K \iff \alpha / \beta \in \mathcal{O}_K^\times$.
69. Indeed, $\alpha = u \beta, \beta = v \alpha$ ($u, v \in \mathcal{O}_K$) force $u v = 1$, i.e. $u \in \mathcal{O}_K^\times$.
Stage 4 (Inductive cylinder shrinking for $r - 1$ sign-patterned units).
70. Fix $k \in \{1, \dots, r - 1\}$ (since $r \ge 2$, $\{1, \dots, r\} \setminus \{k\} \neq \emptyset$).
71. Inductively pick nonzero $\alpha^{(t)} \in \mathcal{O}_K$ with $|N_{K/\mathbb{Q}}(\alpha^{(t)})| \le M_K$.
72. Base $t = 1$: set $c_j^{(1)} := 1$ ($j \neq k$) and $c_k^{(1)} := M_K^{1/n_k}$, so $\prod (c_j^{(1)})^{n_j} = M_K$.
73. By line 57, pick $\alpha^{(1)} \in \mathcal{O}_K \setminus \{0\}$ with $|\alpha^{(1)}|_j \le c_j^{(1)}$ and $|N_{K/\mathbb{Q}}(\alpha^{(1)})| \le M_K$.
74. Given $\alpha^{(t)} \neq 0$, injectivity of embeddings gives $|\alpha^{(t)}|_j > 0$ for all $j$.
75. Set $c_j^{(t+1)} := \frac{1}{2} |\alpha^{(t)}|_j > 0$ for $j \neq k$.
76. Set $c_k^{(t+1)} := (M_K / \prod_{j \neq k} (c_j^{(t+1)})^{n_j})^{1/n_k} > 0$, so $\prod (c_j^{(t+1)})^{n_j} = M_K$.
77. By line 57, pick $\alpha^{(t+1)} \in \mathcal{O}_K \setminus \{0\}$ with $|\alpha^{(t+1)}|_j \le c_j^{(t+1)}$ and $|N_{K/\mathbb{Q}}(\alpha^{(t+1)})| \le M_K$.
78. Then $|\alpha^{(t+1)}|_j \le \frac{1}{2} |\alpha^{(t)}|_j < |\alpha^{(t)}|_j$ for all $j \neq k$.
79. By induction, $t_2 > t_1 \ge 1$ implies $|\alpha^{(t_2)}|_j < |\alpha^{(t_1)}|_j$ for all $j \neq k$.
80. Every ideal $\alpha^{(t)} \mathcal{O}_K$ lies in the finite set $\mathcal{P}(M_K)$ (line 67).
81. By pigeonhole, some $1 \le t_1 < t_2$ satisfy $\alpha^{(t_1)} \mathcal{O}_K = \alpha^{(t_2)} \mathcal{O}_K$.
82. By line 68, $u_k := \alpha^{(t_2)} / \alpha^{(t_1)} \in \mathcal{O}_K^\times$.
83. By line 79, $|u_k|_j = |\alpha^{(t_2)}|_j / |\alpha^{(t_1)}|_j < 1$ for every $j \neq k$.
84. Hence $L_j(u_k) = n_j \ln|u_k|_j < 0$ for every $j \neq k$.
85. By line 17, $\sum_{j=1}^r L_j(u_k) = 0$, so $L_k(u_k) = -\sum_{j \neq k} L_j(u_k) > 0$.
86. Repeating for $k = 1, \dots, r - 1$ gives units $u_1, \dots, u_{r-1} \in \mathcal{O}_K^\times$.
87. Form the $(r - 1) \times (r - 1)$ matrix $A = (a_{kj})$ with $a_{kj} := L_j(u_k)$ ($1 \le k, j \le r - 1$).
88. For $k \neq j$, line 84 gives $a_{kj} < 0$; for $k = j$, line 85 gives $a_{kk} > 0$.
89. Since $k \le r - 1 < r$, line 84 also gives $L_r(u_k) < 0$.
90. By line 17, the $k$-th row sum is $\sum_{j=1}^{r-1} a_{kj} = -L_r(u_k) > 0$.
91. Because $a_{kj} < 0$ for $j \neq k$, $|a_{kj}| = -a_{kj}$.
92. Hence $a_{kk} - \sum_{j \neq k} |a_{kj}| = a_{kk} + \sum_{j \neq k} a_{kj} = -L_r(u_k) > 0$.
93. Thus $A \in M_{r-1}(\mathbb{R})$ is strictly diagonally dominant.
94. Record also that $a_{kk} > 0$ holds even when $m = r - 1 = 1$.
Stage 5 (Invertibility of $A$, exact rank $s = r - 1$, and explicit group splitting).
95. Set $m := r - 1 \ge 1$, and suppose $x = (x_1, \dots, x_m)^\top \in \mathbb{R}^m$ satisfies $A x = 0$.
96. Suppose for contradiction $x \neq 0$, and pick $k \in \{1, \dots, m\}$ maximizing $|x_k| > 0$.
97. The $k$-th row of $A x = 0$ reads $a_{kk} x_k = -\sum_{j \neq k} a_{kj} x_j$.
98. Taking absolute values gives $a_{kk} |x_k| \le \sum_{j \neq k} |a_{kj}| |x_j| \le \left(\sum_{j \neq k} |a_{kj}|\right) |x_k|$.
99. Dividing by $|x_k| > 0$ gives $a_{kk} \le \sum_{j \neq k} |a_{kj}|$, contradicting line 92 (also at $m = 1$ with empty sum $0 < a_{11}$).
100. Hence $x = 0$ is the sole solution of $A x = 0$, proving $\det(A) \neq 0$.
101. Consequently, the $r - 1$ rows of $A$ are $\mathbb{R}$-linearly independent in $\mathbb{R}^{r-1}$.
102. Let $\pi : H \to \mathbb{R}^{r-1}$ drop the $r$-th coordinate; the $k$-th row of $A$ is $\pi(L(u_k))$.
103. If $\sum_{k=1}^{r-1} t_k L(u_k) = 0$ ($t_k \in \mathbb{R}$), applying $\pi$ gives $\sum_{k=1}^{r-1} t_k \pi(L(u_k)) = 0$.
104. By line 101, $t_1 = \dots = t_{r-1} = 0$, so $L(u_1), \dots, L(u_{r-1}) \in \Gamma$ are $\mathbb{R}$-linearly independent.
105. Therefore the rank $s$ of the free abelian group $\Gamma$ (line 39) satisfies $s \ge r - 1$.
106. Combining $s \ge r - 1$ with $s \le r - 1$ (line 41) yields $s = r - 1 = r_1 + r_2 - 1$.
107. Thus $\Gamma$ is a full-rank lattice in $H$ with $\mathbb{Z}$-basis $L(\varepsilon_1), \dots, L(\varepsilon_{r-1})$ ($\varepsilon_j \in \mathcal{O}_K^\times$).
108. Define $\Psi : \mu(K) \times \mathbb{Z}^{r-1} \to \mathcal{O}_K^\times$ by $\Psi(\zeta, (e_j)) := \zeta \prod_{j=1}^{r-1} \varepsilon_j^{e_j}$.
109. Since $\mathcal{O}_K^\times$ is abelian, $\Psi$ is a homomorphism.
110. Injectivity: if $\zeta \prod \varepsilon_j^{e_j} = 1$, applying $L$ ($L(\zeta) = 0$) gives $\sum e_j L(\varepsilon_j) = 0$.
111. Since $L(\varepsilon_j)$ form a $\mathbb{Z}$-basis of $\Gamma$, all $e_j = 0$, leaving $\zeta = 1$.
112. Surjectivity: given $u \in \mathcal{O}_K^\times$, expand $L(u) = \sum e_j L(\varepsilon_j)$ ($e_j \in \mathbb{Z}$).
113. Set $\zeta := u \prod \varepsilon_j^{-e_j} \in \mathcal{O}_K^\times$; then $L(\zeta) = L(u) - \sum e_j L(\varepsilon_j) = 0$.
114. By line 28, $\zeta \in \mu(K)$, and $u = \Psi(\zeta, (e_j))$.
115. Thus $\Psi : \mu(K) \times \mathbb{Z}^{r_1 + r_2 - 1} \xrightarrow{\sim} \mathcal{O}_K^\times$ is an isomorphism.
116. Regulator note: $R_K := |\det(L_j(\varepsilon_k))_{1 \le j, k \le r-1}|$.
117. Since $\bigoplus \mathbb{Z} L(u_k) \subseteq \Gamma$ has finite index, $|\det(A)| = [\Gamma : \bigoplus \mathbb{Z} L(u_k)] R_K > 0$, so $R_K > 0$.
118. Check all extreme signatures $(r_1, r_2)$:
119. $(1, 0)$ ($K = \mathbb{Q}$): $r = 1$, $s = 0$, $\mu(\mathbb{Q}) = \{\pm 1\} = \mathbb{Z}^\times$.
120. $(0, 1)$ (imaginary quadratic): $r = 1$, $s = 0$, $\mathcal{O}_K^\times = \mu(K)$ (order $2, 4$, or $6$).
121. $r_2 = 0, r_1 \ge 2$ (totally real): $\pi^{r_2} = 1$, $n_k = 1$, $\operatorname{vol}(C(c)) = 2^n \prod c_k > 2^n \sqrt{|d_K|}$.
122. $r_1 = 0, r_2 \ge 2$ (totally complex): $2^{r_1} = 1$, $n_k = 2$, $\operatorname{vol}(C(c)) = \pi^{r_2} \prod c_k^2 > 2^{r_2} \sqrt{|d_K|}$.
123. $r = 2$: $m = 1$, $A = (L_1(u_1))$ with $L_1(u_1) = -L_2(u_1) > 0$.
124. Verify line 8: $P_2 = \begin{pmatrix} 1 & 1 \\ i & -i \end{pmatrix}$ gives $(\operatorname{Re}\tau, \operatorname{Im}\tau) P_2 = (\tau, \bar{\tau})$ with $\det(P_2) = -2i$.
125. Applying $P_2$ to each complex pair multiplies $\det(B)$ by $(-2i)^{r_2}$, confirming line 9.
126. Note also $|\det(P_2)| = 2$, so $|\det(M)| = 2^{r_2} |\det(B)|$ and $|\det(B)| = 2^{-r_2} \sqrt{|d_K|}$.
127. Verify line 9 ($d_K \in \mathbb{Z} \setminus \{0\}$): since $M_{i,\iota} = \iota(\omega_i)$, $(M M^\top)_{ij} = \sum_\iota \iota(\omega_i)\iota(\omega_j) = \operatorname{Tr}_{K/\mathbb{Q}}(\omega_i \omega_j) \in \mathbb{Z}$.
128. By separability of $K/\mathbb{Q}$, $\det(M M^\top) = \det(M)^2 = d_K \in \mathbb{Z} \setminus \{0\}$, so $|\det(M)| = \sqrt{|d_K|} > 0$.
129. Verify line 36: for $v = \sum_{j=1}^s \lambda_j w_j \in \Gamma \subseteq W$, set $v_0 = \sum \lfloor \lambda_j \rfloor w_j \in \Gamma_0$.
130. Then $p := v - v_0 = \sum (\lambda_j - \lfloor \lambda_j \rfloor) w_j \in P \cap \Gamma$, and distinct cosets give distinct $p$.
131. Verify line 46: since $\sigma(\omega_1), \dots, \sigma(\omega_n)$ is a basis of $\mathbb{R}^n$, every $z \in \mathbb{R}^n$ writes uniquely as $z = \lambda + d$ ($\lambda \in \Lambda, d \in D$).
132. Translation invariance of Lebesgue measure gives $\operatorname{vol}(A_\lambda) = \operatorname{vol}(U \cap (D + \lambda))$, and countable additivity gives $\sum_\lambda \operatorname{vol}(A_\lambda) = \operatorname{vol}(U)$.
133. If all $A_\lambda \subseteq D$ were pairwise disjoint, $\sum_\lambda \operatorname{vol}(A_\lambda) \le \operatorname{vol}(D)$, contradicting $\operatorname{vol}(U) > \operatorname{vol}(D)$.
134. Thus $A_{\lambda_1} \cap A_{\lambda_2} \neq \emptyset$ for some $\lambda_1 \neq \lambda_2$, yielding $x = z + \lambda_1, y = z + \lambda_2 \in U$ with $x - y = \lambda_1 - \lambda_2 \in \Lambda \setminus \{0\}$.
135. Verify line 61 minimal polynomial integrality: since $\alpha \in \mathcal{O}_K$, its minimal polynomial over $\mathbb{Q}$ lies in $\mathbb{Z}[X]$ (as $\mathbb{Z}$ is integrally closed).
136. Also $N_{K/\mathbb{Q}}(\alpha) = (N_{\mathbb{Q}(\alpha)/\mathbb{Q}}(\alpha))^{[K:\mathbb{Q}(\alpha)]} = ((-1)^q b_0)^{n/q}$ holds by tower transitivity of norms.
137. Verify line 76 positivity: $M_K > 0$ and $c_j^{(t+1)} > 0$ for all $j \neq k$, so $c_k^{(t+1)} > 0$ is strictly well-defined.
138. Verify line 82 that $\alpha^{(t_2)} / \alpha^{(t_1)}$ is defined: both $\alpha^{(t_1)}$ and $\alpha^{(t_2)}$ are nonzero by line 57.
139. Verify line 98 triangle inequality: $|a_{kk} x_k| = |-\sum_{j \neq k} a_{kj} x_j| \le \sum_{j \neq k} |a_{kj}| |x_j|$ since $a_{kk} > 0$.
140. Verify line 110 independence of $\zeta$: $L(\zeta \prod \varepsilon_j^{e_j}) = L(\zeta) + \sum e_j L(\varepsilon_j) = \sum e_j L(\varepsilon_j)$ by line 15.
141. Verify line 113 that $\zeta \in \mathcal{O}_K^\times$: both $u$ and $\varepsilon_j^{-1}$ lie in $\mathcal{O}_K^\times$, which is closed under products.
142. Summarize all components of the theorem:
143. (a) $\mu(K) = \ker(L|_{\mathcal{O}_K^\times})$ is finite and cyclic (lines 28-30).
144. (b) $L(\mathcal{O}_K^\times)$ is free abelian of rank $r_1 + r_2 - 1$ (line 42 for $r = 1$, line 106 for $r \ge 2$).
145. (c) $\mathcal{O}_K^\times \cong \mu(K) \times \mathbb{Z}^{r_1 + r_2 - 1}$ explicitly via $\Psi$ (line 115), completing the proof.
