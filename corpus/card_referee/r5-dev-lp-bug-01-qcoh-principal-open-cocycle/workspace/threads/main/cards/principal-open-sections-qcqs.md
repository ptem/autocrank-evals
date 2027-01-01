+++
title = "Sections of a quasi-coherent module over the nonvanishing locus of a line-bundle section"
kind = "claim"
+++

## Statement

Let $X$ be a quasi-compact, quasi-separated scheme, let $\mathcal{L}$ be an invertible $\mathcal{O}_X$-module, let $s \in \Gamma(X, \mathcal{L})$ with nonvanishing locus $X_s \subseteq X$, and let $\mathcal{F}$ be a quasi-coherent $\mathcal{O}_X$-module. Set $\Gamma_*(X, \mathcal{L}, \mathcal{F}) := \bigoplus_{d \ge 0} \Gamma(X, \mathcal{F} \otimes_{\mathcal{O}_X} \mathcal{L}^{\otimes d})$ over $\Gamma_*(X, \mathcal{L}) := \bigoplus_{d \ge 0} \Gamma(X, \mathcal{L}^{\otimes d})$. Then the canonical map $\Phi : \Gamma_*(X, \mathcal{L}, \mathcal{F})_{(s)} \to \Gamma(X_s, \mathcal{F}|_{X_s})$ is an isomorphism.

## Proof

Stage 1 (Finite affine trivializing cover and quasi-separated overlap refinement).
1. Since $X$ is quasi-compact and $\mathcal{L}$ is locally free of rank $1$, cover $X$ by finitely many affine opens.
2. Write $X = \bigcup_{i=1}^n U_i$ with $U_i = \operatorname{Spec} A_i$ and $\mathcal{L}|_{U_i} = \mathcal{O}_{U_i} q_i$.
3. Each $q_i \in \Gamma(U_i, \mathcal{L})$ is a nowhere-vanishing basis section on $U_i$.
4. On every overlap $U_{ij} := U_i \cap U_j$, both $q_i|_{U_{ij}}$ and $q_j|_{U_{ij}}$ freely generate $\mathcal{L}|_{U_{ij}}$.
5. Hence there is a unique unit $g_{ij} \in \Gamma(U_{ij}, \mathcal{O}_X^\times)$ with $q_i|_{U_{ij}} = g_{ij} q_j|_{U_{ij}}$.
6. Uniqueness yields $g_{ii} = 1$, $g_{ji} = g_{ij}^{-1}$, and $g_{ik} = g_{ij} g_{jk}$ on $U_i \cap U_j \cap U_k$.
7. For every $m \ge 0$, the tensor power $q_i^{\otimes m}$ freely generates $\mathcal{L}^{\otimes m}|_{U_i}$.
8. On $U_{ij}$, these generators obey $q_i^{\otimes m}|_{U_{ij}} = g_{ij}^m q_j^{\otimes m}|_{U_{ij}}$.
9. Restrict $s \in \Gamma(X, \mathcal{L})$ to $U_i$ and write $s|_{U_i} = f_i q_i$ with unique $f_i \in A_i$.
10. On $U_{ij}$, equating $f_i q_i = s|_{U_{ij}} = f_j q_j$ and using $q_i = g_{ij} q_j$ gives $f_i g_{ij} q_j = f_j q_j$.
11. Since $q_j$ is a basis on $U_{ij}$, we obtain $f_j = g_{ij} f_i$ and $f_i = g_{ij}^{-1} f_j$ in $\Gamma(U_{ij}, \mathcal{O}_X)$.
12. Recall that the nonvanishing locus is $X_s := \{x \in X : s_x \notin \mathfrak{m}_x \mathcal{L}_x\}$.
13. On $U_i = \operatorname{Spec} A_i$, $\mathcal{L}_x \cong \mathcal{O}_{X,x} q_{i,x}$ identifies $s_x \notin \mathfrak{m}_x \mathcal{L}_x$ with $f_i \notin \mathfrak{p}_x$.
14. Therefore $X_s \cap U_i = D(f_i) = \operatorname{Spec}((A_i)_{f_i})$ is a principal affine open of $U_i$.
15. Consequently $X_s = \bigcup_{i=1}^n D(f_i)$ is an open subscheme covered by $n$ affine charts.
16. By quasi-coherence of $\mathcal{F}$, setting $M_i := \Gamma(U_i, \mathcal{F})$ gives $\mathcal{F}|_{U_i} \cong \widetilde{M_i}$.
17. For any $h \in A_i$, quasi-coherence gives canonical isomorphisms $\Gamma(D(h), \mathcal{F}) \cong (M_i)_h$.
18. In particular, $\Gamma(D(f_i), \mathcal{F}) \cong (M_i)_{f_i}$ for each $1 \le i \le n$.
19. Likewise $\mathcal{F} \otimes \mathcal{L}^{\otimes m}$ is quasi-coherent with $\Gamma(U_i, \mathcal{F} \otimes \mathcal{L}^{\otimes m}) = M_i \cdot q_i^{\otimes m}$.
20. Every $\tau \in \Gamma(U_i, \mathcal{F} \otimes \mathcal{L}^{\otimes m})$ writes uniquely as $\tau = w_i \otimes q_i^{\otimes m}$ ($w_i \in M_i$).
21. Because $X$ is quasi-separated, every affine overlap $U_{ij} = U_i \cap U_j$ is quasi-compact.
22. Thus each $U_{ij}$ has a finite affine cover $U_{ij} = \bigcup_{k=1}^{r_{ij}} V_{ijk}$ with $V_{ijk} = \operatorname{Spec} B_{ijk}$.
23. Let $\alpha_{ijk} : A_i \to B_{ijk}$ and $\beta_{ijk} : A_j \to B_{ijk}$ be the restriction ring maps.
24. Setting $N_{ijk} := \Gamma(V_{ijk}, \mathcal{F})$, we have $N_{ijk} \cong M_i \otimes_{A_i} B_{ijk} \cong M_j \otimes_{A_j} B_{ijk}$.
25. Moreover, $V_{ijk} \cap X_s = D(\alpha_{ijk}(f_i)) = D(\beta_{ijk}(f_j))$ inside $\operatorname{Spec} B_{ijk}$.
26. Indeed, line 11 yields $\beta_{ijk}(f_j) = (g_{ij}|_{V_{ijk}}) \alpha_{ijk}(f_i)$ with $g_{ij}|_{V_{ijk}} \in B_{ijk}^\times$.
27. Thus localizing at $\alpha_{ijk}(f_i)$ equals localizing at $\beta_{ijk}(f_j)$, so $\Gamma(V_{ijk} \cap X_s, \mathcal{F}) \cong (N_{ijk})_{\alpha_{ijk}(f_i)}$.
28. Define the canonical map $\Phi : \Gamma_*(X, \mathcal{L}, \mathcal{F})_{(s)} \to \Gamma(X_s, \mathcal{F}|_{X_s})$ on fractions.
29. For $t \in \Gamma(X, \mathcal{F} \otimes \mathcal{L}^{\otimes d})$ ($d \ge 0$), $s^{\otimes d}|_{X_s}$ freely generates $\mathcal{L}^{\otimes d}|_{X_s}$.
30. Hence there is a unique $\Phi(t / s^d) \in \Gamma(X_s, \mathcal{F})$ with $\Phi(t / s^d) \otimes s^{\otimes d}|_{X_s} = t|_{X_s}$.
31. On $D(f_i)$, writing $t|_{U_i} = t_i \otimes q_i^{\otimes d}$ gives $s^{\otimes d}|_{U_i} = f_i^d q_i^{\otimes d}$ and $\Phi(t/s^d)|_{D(f_i)} = t_i / f_i^d$.
32. Replacing $t / s^d$ by $(t \otimes s^k) / s^{d+k}$ maps $t_i / f_i^d$ to $(f_i^k t_i) / f_i^{d+k} = t_i / f_i^d$.
33. Clearly $\Phi$ is $\Gamma(X, \mathcal{O}_X)$-linear since restriction and tensoring by $s$ are linear.
Stage 2 (Proof of injectivity of $\Phi$ and local overlap annihilation).
34. Suppose $t / s^d \in \Gamma_*(X, \mathcal{L}, \mathcal{F})_{(s)}$ ($t \in \Gamma(X, \mathcal{F} \otimes \mathcal{L}^{\otimes d})$) satisfies $\Phi(t / s^d) = 0$.
35. We must find $m \ge 0$ such that $t \otimes s^{\otimes m} = 0$ in $\Gamma(X, \mathcal{F} \otimes \mathcal{L}^{\otimes (d+m)})$.
36. For each $i \in \{1, \dots, n\}$, write $t|_{U_i} = t_i \otimes q_i^{\otimes d}$ with $t_i \in M_i$.
37. By line 31, $\Phi(t / s^d) = 0$ implies $\Phi(t / s^d)|_{D(f_i)} = t_i / f_i^d = 0$ in $(M_i)_{f_i}$.
38. By definition of localization at $f_i$, there exists $m_i \ge 0$ with $f_i^{m_i} t_i = 0$ in $M_i$.
39. Since $\{U_1, \dots, U_n\}$ is finite, set $m := \max_{1 \le i \le n} m_i \ge 0$.
40. Then $f_i^m t_i = f_i^{m - m_i}(f_i^{m_i} t_i) = 0$ in $M_i$ for every $1 \le i \le n$.
41. Evaluate $t \otimes s^{\otimes m} \in \Gamma(X, \mathcal{F} \otimes \mathcal{L}^{\otimes (d+m)})$ on each $U_i$.
42. By line 9, $s^{\otimes m}|_{U_i} = (f_i q_i)^{\otimes m} = f_i^m q_i^{\otimes m}$ in $\Gamma(U_i, \mathcal{L}^{\otimes m})$.
43. By bilinearity over $\mathcal{O}_{U_i}$, $(t \otimes s^{\otimes m})|_{U_i} = (t_i \otimes q_i^{\otimes d}) \otimes (f_i^m q_i^{\otimes m})$.
44. Pulling $f_i^m \in A_i$ across $\otimes$ gives $(t \otimes s^{\otimes m})|_{U_i} = (f_i^m t_i) \otimes q_i^{\otimes (d+m)}$.
45. By line 40, $f_i^m t_i = 0$, so $(t \otimes s^{\otimes m})|_{U_i} = 0$ for every $1 \le i \le n$.
46. Since $\mathcal{F} \otimes \mathcal{L}^{\otimes (d+m)}$ is a sheaf and $X = \bigcup_i U_i$, $t \otimes s^{\otimes m} = 0$ globally.
47. Hence $t / s^d = (t \otimes s^{\otimes m}) / s^{d+m} = 0$ in $\Gamma_*(X, \mathcal{L}, \mathcal{F})_{(s)}$.
48. Thus $\ker(\Phi) = 0$, proving $\Phi$ is injective (using only quasi-compactness).
49. We now record a local annihilation lemma on the overlap charts $V_{ijk} \subseteq U_{ij}$.
50. Let $\xi, \eta \in \Gamma(V_{ijk}, \mathcal{F} \otimes \mathcal{L}^{\otimes e})$ agree on $V_{ijk} \cap X_s$.
51. Since $V_{ijk} \subseteq U_i$, $q_i^{\otimes e}|_{V_{ijk}}$ freely generates $\mathcal{L}^{\otimes e}|_{V_{ijk}}$.
52. Write $(\xi - \eta)|_{V_{ijk}} = \delta \otimes q_i^{\otimes e}|_{V_{ijk}}$ with unique $\delta \in N_{ijk}$.
53. On $V_{ijk} \cap X_s = D(\alpha_{ijk}(f_i))$, $\xi - \eta$ becomes $(\delta / 1) \otimes q_i^{\otimes e}$ in $(N_{ijk})_{\alpha_{ijk}(f_i)} \cdot q_i^{\otimes e}$.
54. Because $q_i^{\otimes e}$ is a basis there, $(\xi - \eta)|_{V_{ijk} \cap X_s} = 0$ forces $\delta / 1 = 0$ in $(N_{ijk})_{\alpha_{ijk}(f_i)}$.
55. Hence there exists $m_{ijk} \ge 0$ with $\alpha_{ijk}(f_i)^{m_{ijk}} \delta = 0$ in $N_{ijk}$.
56. Equivalently, $((\xi - \eta) \otimes s^{\otimes m_{ijk}})|_{V_{ijk}} = 0$ in $\Gamma(V_{ijk}, \mathcal{F} \otimes \mathcal{L}^{\otimes (e + m_{ijk})})$.
57. Likewise, if $a, b \in N_{ijk}$ agree in $(N_{ijk})_{\alpha_{ijk}(f_i)}$, then $\alpha_{ijk}(f_i)^N (a - b) = 0$ for some $N \ge 0$.
58. Since $\beta_{ijk}(f_j) = (g_{ij}|_{V_{ijk}}) \alpha_{ijk}(f_i)$ with $g_{ij}|_{V_{ijk}}$ a unit, $\beta_{ijk}(f_j)^N (a - b) = 0$ too.
59. There are only finitely many triples $(i, j, k)$ with $1 \le i, j \le n$ and $1 \le k \le r_{ij}$.
60. This finiteness is where quasi-separatedness of $X$ is essential.
61. Without quasi-separatedness, $U_i \cap U_j$ could need infinitely many $V_{ijk}$ with unbounded $m_{ijk}$.
62. Under our hypotheses, taking the maximum over all $(i, j, k)$ yields one uniform $N \ge 0$.
63. Since $U_{ij} = \bigcup_{k=1}^{r_{ij}} V_{ijk}$, agreement on every $V_{ijk}$ implies agreement on $U_{ij}$.
64. Note the degenerate cases $X = \emptyset$ (where $n = 0$ and $\Phi$ is $0 \to 0$) and $X_s = \emptyset$.
65. If $X_s = \emptyset$, every $f_i$ is nilpotent, so $\Gamma(X_s, \mathcal{F}) = 0$ and $\Phi(0/1) = 0$.
66. Assume henceforth $X_s \neq \emptyset$; we now lift an arbitrary section over $X_s$.
Stage 3 (Local lifting of an arbitrary section $t' \in \Gamma(X_s, \mathcal{F}|_{X_s})$ on each chart $U_i$).
67. Fix an arbitrary section $t' \in \Gamma(X_s, \mathcal{F}|_{X_s})$.
68. For each $i \in \{1, \dots, n\}$, restrict $t'$ to the principal open $D(f_i) = X_s \cap U_i$.
69. Under $\Gamma(D(f_i), \mathcal{F}) \cong (M_i)_{f_i}$ (line 18), represent $t'|_{D(f_i)}$ as a fraction.
70. Choose $e_i \ge 0$ and $t'_i \in M_i$ such that $t'|_{D(f_i)} = t'_i / f_i^{e_i}$ in $(M_i)_{f_i}$.
71. For any integer $c \ge 0$, $t'_i / f_i^{e_i} = (f_i^c t'_i) / f_i^{e_i + c}$ in $(M_i)_{f_i}$.
72. Since $n$ is finite, define the common exponent $e_0 := \max_{1 \le i \le n} e_i \ge 0$.
73. For each $i \in \{1, \dots, n\}$, set $u_i := f_i^{e_0 - e_i} t'_i \in M_i = \Gamma(U_i, \mathcal{F})$.
74. By line 71 with $c = e_0 - e_i \ge 0$, $u_i / f_i^{e_0} = t'_i / f_i^{e_i} = t'|_{D(f_i)}$ in $(M_i)_{f_i}$.
75. Equivalently, under $M_i \to (M_i)_{f_i}$, the image of $u_i$ equals $f_i^{e_0} (t'|_{D(f_i)})$.
76. Next examine how $u_i$ restricts to each overlap chart $V_{ijk} \subseteq U_{ij}$.
77. On $V_{ijk} \cap X_s = D(\alpha_{ijk}(f_i)) = D(\beta_{ijk}(f_j))$, both $t'|_{D(f_i)}$ and $t'|_{D(f_j)}$ restrict to $t'|_{V_{ijk} \cap X_s}$.
78. Let $\rho_{ijk}^{(i)} : M_i \to N_{ijk}$ and $\rho_{ijk}^{(j)} : M_j \to N_{ijk}$ denote restriction to $V_{ijk}$.
79. Restricting line 74 from $D(f_i)$ gives $\rho_{ijk}^{(i)}(u_i) / \alpha_{ijk}(f_i)^{e_0} = t'|_{V_{ijk} \cap X_s}$.
80. Restricting line 74 from $D(f_j)$ gives $\rho_{ijk}^{(j)}(u_j) / \beta_{ijk}(f_j)^{e_0} = t'|_{V_{ijk} \cap X_s}$.
81. Equating both yields $\rho_{ijk}^{(i)}(u_i) / \alpha_{ijk}(f_i)^{e_0} = \rho_{ijk}^{(j)}(u_j) / \beta_{ijk}(f_j)^{e_0}$ on $V_{ijk} \cap X_s$.
82. When $e_0 = 0$, $\alpha_{ijk}(f_i)^0 = 1 = \beta_{ijk}(f_j)^0$, so $u_i$ lifts $t'|_{D(f_i)}$ at twist $0$.
83. In general $e_0 > 0$, so we pass to a twist $\mathcal{F} \otimes \mathcal{L}^{\otimes (e_0 + N)}$.
84. On each $U_i$, define $v_i := u_i \otimes q_i^{\otimes e_0} \in \Gamma(U_i, \mathcal{F} \otimes \mathcal{L}^{\otimes e_0})$.
85. Since $s^{\otimes e_0}|_{D(f_i)} = f_i^{e_0} q_i^{\otimes e_0}$, we have $v_i|_{D(f_i)} = (u_i / f_i^{e_0}) \otimes s^{\otimes e_0}|_{D(f_i)}$.
86. Substituting line 74 gives $v_i|_{D(f_i)} = t'|_{D(f_i)} \otimes s^{\otimes e_0}|_{D(f_i)}$.
87. Since $t' \otimes s^{\otimes e_0}|_{X_s}$ is global on $X_s$, $v_i$ and $v_j$ agree on $V_{ijk} \cap X_s$.
88. On $V_{ijk}$ itself, $v_i$ and $v_j$ need not coincide because $N_{ijk} \to (N_{ijk})_{\alpha_{ijk}(f_i)}$ may have torsion.
89. To clear this overlap torsion, inspect the local sections of $u_i$ and $u_j$ in $N_{ijk}$.
90. Set $a_{ijk} := \rho_{ijk}^{(i)}(u_i) \in N_{ijk}$ and $b_{ijk} := \rho_{ijk}^{(j)}(u_j) \in N_{ijk}$.
91. Recall from line 26 that $\beta_{ijk}(f_j) = (g_{ij}|_{V_{ijk}}) \alpha_{ijk}(f_i)$ in $B_{ijk}$.
92. On $V_{ijk} \cap X_s$, $a_{ijk}$ represents $f_i^{e_0} t'$ while $b_{ijk}$ represents $f_j^{e_0} t'$.
93. For $i = j$, $u_i = u_j$, so $a_{iik} - b_{iik} = 0$ identically on every $V_{iik}$.
94. Thus only pairs $i \neq j$ across the finitely many opens $V_{ijk}$ require clearing.
95. For each triple $(i, j, k)$, $V_{ijk} = \operatorname{Spec} B_{ijk}$ is affine and $\mathcal{F}|_{V_{ijk}} \cong \widetilde{N_{ijk}}$.
96. Since $\Gamma(V_{ijk} \cap X_s, \mathcal{F}) \cong (N_{ijk})_{\alpha_{ijk}(f_i)}$, equality on $V_{ijk} \cap X_s$ means annihilation by a power of $\alpha_{ijk}(f_i)$.
97. Taking the maximum exponent over all $(i, j, k)$ gives one uniform $N \ge 0$.
98. We now execute the overlap comparison and sheaf gluing across all $U_{ij}$.
Stage 4 (Overlap comparison on $V_{ijk}$ and gluing across $U_i \cap U_j$).
99. Fix any pair $(i, j)$ and any affine open $V_{ijk} \subseteq U_{ij}$.
100. By line 81, $a_{ijk} = u_i|_{V_{ijk}}$ and $b_{ijk} = u_j|_{V_{ijk}}$ both yield $t'|_{V_{ijk} \cap X_s}$ after inverting $f_i$ (or $f_j$).
101. Since both lift $t'|_{V_{ijk} \cap X_s}$ at common degree $e_0$, their difference $a_{ijk} - b_{ijk}$ vanishes in $(N_{ijk})_{\alpha_{ijk}(f_i)}$.
102. By line 57, there exists $m_{ijk} \ge 0$ with $\alpha_{ijk}(f_i)^{m_{ijk}} (a_{ijk} - b_{ijk}) = 0$ in $N_{ijk}$.
103. Equivalently, $\alpha_{ijk}(f_i)^{m_{ijk}} \rho_{ijk}^{(i)}(u_i) = \alpha_{ijk}(f_i)^{m_{ijk}} \rho_{ijk}^{(j)}(u_j)$ in $\Gamma(V_{ijk}, \mathcal{F})$.
104. Since the set of triples $(i, j, k)$ is finite, set $N := \max_{i, j, k} m_{ijk} \ge 0$.
105. Multiplying line 102 by $\alpha_{ijk}(f_i)^{N - m_{ijk}}$ gives $\alpha_{ijk}(f_i)^N a_{ijk} = \alpha_{ijk}(f_i)^N b_{ijk}$ in $N_{ijk}$.
106. On each affine chart $U_i$, define $\tilde{u}_i := f_i^N u_i = f_i^{N + e_0 - e_i} t'_i \in M_i$.
107. Restricting to $V_{ijk}$ gives $\tilde{u}_i|_{V_{ijk}} = \alpha_{ijk}(f_i)^N a_{ijk}$ and $\tilde{u}_j|_{V_{ijk}} = \beta_{ijk}(f_j)^N b_{ijk}$.
108. Because $D(\alpha_{ijk}(f_i)) = D(\beta_{ijk}(f_j))$, line 105 implies $\tilde{u}_i|_{V_{ijk}} = \tilde{u}_j|_{V_{ijk}}$ in $\Gamma(V_{ijk}, \mathcal{F})$.
109. Since $U_{ij} = \bigcup_{k=1}^{r_{ij}} V_{ijk}$ and $\mathcal{F}$ is a sheaf, $\tilde{u}_i|_{U_{ij}} = \tilde{u}_j|_{U_{ij}}$ in $\Gamma(U_{ij}, \mathcal{F})$.
110. Tensor on each $U_i$ by $q_i^{\otimes (e_0 + N)}$ to form $w_i := \tilde{u}_i \otimes q_i^{\otimes (e_0 + N)} \in \Gamma(U_i, \mathcal{F} \otimes \mathcal{L}^{\otimes (e_0 + N)})$.
111. Observe that $w_i = v_i \otimes s^{\otimes N}|_{U_i}$ since $v_i = u_i \otimes q_i^{\otimes e_0}$ and $s^{\otimes N}|_{U_i} = f_i^N q_i^{\otimes N}$.
112. Because $\tilde{u}_i|_{U_{ij}} = \tilde{u}_j|_{U_{ij}}$ (line 109), the sections $w_i$ and $w_j$ agree on every double overlap $U_{ij}$.
113. Verify the sheaf gluing axioms for $\{w_i\}_{i=1}^n$ on the open cover $X = \bigcup_{i=1}^n U_i$.
114. Each $w_i$ lies in $\Gamma(U_i, \mathcal{F} \otimes \mathcal{L}^{\otimes (e_0 + N)})$.
115. For every $(i, j)$, line 112 gives $w_i|_{U_i \cap U_j} = w_j|_{U_i \cap U_j}$ in $\Gamma(U_i \cap U_j, \mathcal{F} \otimes \mathcal{L}^{\otimes (e_0 + N)})$.
116. By sheaf gluing, there is a unique global section $t \in \Gamma(X, \mathcal{F} \otimes \mathcal{L}^{\otimes (e_0 + N)})$ with $t|_{U_i} = w_i$.
117. Set $d := e_0 + N \ge 0$, independent of $i$.
118. Then $t \in \Gamma(X, \mathcal{F} \otimes \mathcal{L}^{\otimes d})$ has degree $d$ in $\Gamma_*(X, \mathcal{L}, \mathcal{F})$.
119. Thus $t / s^d$ is a well-defined element of $\Gamma_*(X, \mathcal{L}, \mathcal{F})_{(s)}$.
120. When $e_0 = N = 0$, $d = 0$, $\mathcal{L}^{\otimes 0} = \mathcal{O}_X$, $w_i = u_i$, and $t \in \Gamma(X, \mathcal{F})$.
121. For $d > 0$, $t$ lies in the twisted sections $\Gamma(X, \mathcal{F} \otimes \mathcal{L}^{\otimes d})$.
122. Notice that choosing $N$ used only the finite covers $\{U_i\}$ and $\{V_{ijk}\}$.
123. Neither Noetherianity of $X$ nor coherence of $\mathcal{F}$ was ever used.
124. Only quasi-compactness, quasi-separatedness, and quasi-coherence of $\mathcal{F}$ entered.
125. Because $X_s = \bigcup_{i=1}^n D(f_i)$ and $\mathcal{F}|_{X_s}$ is a sheaf, checking $\Phi(t / s^d) = t'$ reduces to each $D(f_i)$.
126. By line 116, $t|_{U_i} = w_i = \tilde{u}_i \otimes q_i^{\otimes d}$ with $\tilde{u}_i \in M_i$.
127. By line 31, $\Phi(t / s^d)|_{D(f_i)}$ corresponds in $(M_i)_{f_i}$ to $\tilde{u}_i / f_i^d$.
Stage 5 (Verification that $\Phi(t / s^d) = t'$ and module/ring compatibility).
128. Substitute $\tilde{u}_i = f_i^N u_i$ (line 106) and $d = e_0 + N$ (line 117) into $\tilde{u}_i / f_i^d$.
129. We get $\Phi(t / s^d)|_{D(f_i)} = (f_i^N u_i) / f_i^{e_0 + N}$ in $(M_i)_{f_i}$.
130. Canceling $f_i^N$ in $(M_i)_{f_i}$ simplifies this to $u_i / f_i^{e_0}$.
131. By line 74, $u_i / f_i^{e_0} = t'_i / f_i^{e_i}$ in $(M_i)_{f_i}$.
132. By line 70, $t'_i / f_i^{e_i}$ is the image of $t'|_{D(f_i)}$ under $\Gamma(D(f_i), \mathcal{F}) \cong (M_i)_{f_i}$.
133. Hence $\Phi(t / s^d)|_{D(f_i)} = t'|_{D(f_i)}$ for every $1 \le i \le n$.
134. By the sheaf axiom on $X_s = \bigcup_{i=1}^n D(f_i)$, $\Phi(t / s^d) = t'$ in $\Gamma(X_s, \mathcal{F}|_{X_s})$.
135. Since $t'$ was arbitrary, $\Phi$ is surjective.
136. Combining injectivity (line 48) and surjectivity (line 135) shows $\Phi$ is bijective.
137. Since $\Phi$ is $\Gamma(X, \mathcal{O}_X)$-linear (line 33), $\Phi$ is an isomorphism of $\Gamma(X, \mathcal{O}_X)$-modules.
138. Check ring structure when $\mathcal{F} = \mathcal{O}_X$: take $t_1 / s^{d_1}$ and $t_2 / s^{d_2}$ in $\Gamma_*(X, \mathcal{L})_{(s)}$.
139. Writing $t_1|_{U_i} = t_{1,i} q_i^{\otimes d_1}$ and $t_2|_{U_i} = t_{2,i} q_i^{\otimes d_2}$ gives $(t_1 \otimes t_2)|_{U_i} = (t_{1,i} t_{2,i}) q_i^{\otimes (d_1+d_2)}$.
140. Hence $\Phi((t_1 \otimes t_2) / s^{d_1+d_2})|_{D(f_i)} = (t_{1,i} t_{2,i}) / f_i^{d_1+d_2} = (t_{1,i}/f_i^{d_1})(t_{2,i}/f_i^{d_2})$.
141. This equals $\Phi(t_1/s^{d_1})|_{D(f_i)} \cdot \Phi(t_2/s^{d_2})|_{D(f_i)}$ on each $D(f_i)$, hence on $X_s$.
142. Also $\Phi(1/s^0) = 1$, so for $\mathcal{F} = \mathcal{O}_X$, $\Phi$ is a ring isomorphism.
143. For general quasi-coherent $\mathcal{F}$, check $\Gamma_*(X, \mathcal{L})_{(s)}$-module compatibility.
144. Given $a \in \Gamma(X, \mathcal{L}^{\otimes k})$ with $a|_{U_i} = a_i q_i^{\otimes k}$, $(a \otimes t)|_{U_i} = (a_i \tilde{u}_i) \otimes q_i^{\otimes (k+d)}$.
145. On $D(f_i)$, $\Phi((a/s^k)(t/s^d))|_{D(f_i)} = (a_i \tilde{u}_i)/f_i^{k+d} = (a_i/f_i^k)(\tilde{u}_i/f_i^d)$.
146. Thus $\Phi((a/s^k)(t/s^d)) = \Phi(a/s^k) \cdot \Phi(t/s^d)$ in $\Gamma(X_s, \mathcal{F}|_{X_s})$.
147. Therefore $\Phi$ is an isomorphism of $\Gamma_*(X, \mathcal{L})_{(s)}$-modules.
148. Naturality in $\mathcal{F}$ holds because any morphism $\psi : \mathcal{F} \to \mathcal{G}$ commutes with restriction and tensoring.
149. On $D(f_i)$, $\psi(t_i / f_i^d) = \psi_{U_i}(t_i) / f_i^d$, giving $\psi_{X_s} \circ \Phi_{\mathcal{F}} = \Phi_{\mathcal{G}} \circ (\psi_*)_{(s)}$.
150. This completes the proof of $\Gamma_*(X, \mathcal{L}, \mathcal{F})_{(s)} \xrightarrow{\sim} \Gamma(X_s, \mathcal{F}|_{X_s})$.
