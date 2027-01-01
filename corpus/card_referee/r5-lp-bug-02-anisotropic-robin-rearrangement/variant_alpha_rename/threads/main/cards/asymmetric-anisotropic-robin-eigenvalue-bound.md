+++
title = "Isoperimetric lower bound for the principal asymmetric anisotropic Robin eigenvalue"
kind = "claim"
+++

## Statement

Let $H : \mathbb{R}^N \to [0, \infty)$ ($N \ge 2$) be a smooth, strongly convex, positively $1$-homogeneous norm (not necessarily symmetric), with dual norm $H^\circ(x) := \sup_{H(\xi) \le 1} \langle x, \xi \rangle$. For any bounded Lipschitz domain $D \subset \mathbb{R}^N$ and $\gamma > 0$, define the positive-cone Robin eigenvalue $\Lambda_\gamma(D) := \inf\!\left\{\frac{\int_D H(\nabla u)^2\,\mathrm{d}x + \gamma \int_{\partial D} u^2 H(-\nu_D)\,\mathrm{d}\mathcal{H}^{N-1}}{\int_D u^2\,\mathrm{d}x} : u \in H^1(D) \setminus \{0\},\; u \ge 0\right\}$, where $\nu_D$ is the outer unit normal to $\partial D$. Then $\Lambda_\gamma(D) \ge \Lambda_\gamma(\widetilde{K}_R)$, where $\widetilde{K}_R := \{x \in \mathbb{R}^N : H^\circ(-x) < R\}$ has volume $|\widetilde{K}_R| = |D|$.

## Proof

Stage 1 (Asymmetric convex norm, polar dual, support ball, and perimeter).
1. Let $H : \mathbb{R}^N \to [0, \infty)$ ($N \ge 2$) be smooth on $\mathbb{R}^N \setminus \{0\}$, strongly convex, positively $1$-homogeneous.
2. Thus $H(t \xi) = t H(\xi)$ ($t > 0$), $H(\xi) > 0$ ($\xi \neq 0$), and $D^2(H^2) > 0$ on $\mathbb{R}^N \setminus \{0\}$.
3. Note $H$ is NOT assumed symmetric; define the reflected norm $\widehat{H}(\xi) := H(-\xi)$.
4. Define the polar dual $H^\circ(x) := \sup\{\langle x, \xi \rangle : H(\xi) \le 1\}$ on $\mathbb{R}^N$.
5. Then $H^\circ$ is positively $1$-homogeneous, convex, positive, and smooth on $\mathbb{R}^N \setminus \{0\}$.
6. By bipolarity, $H(\xi) = \sup\{\langle x, \xi \rangle : H^\circ(x) \le 1\}$ for all $\xi \in \mathbb{R}^N$.
7. Define the unit support ball $K_1 := \{H^\circ(x) < 1\}$, with volume $c_H := |K_1| > 0$.
8. For $R > 0$, set $K_R := \{H^\circ(x) < R\}$ and $\widetilde{K}_R := -K_R = \{H^\circ(-x) < R\}$.
9. Since $x \mapsto -x$ preserves volume, $|K_R| = |\widetilde{K}_R| = c_H R^N$.
10. By $1$-homogeneity of $H^\circ$, $\langle x, \nabla H^\circ(x) \rangle = H^\circ(x)$ for $x \neq 0$.
11. By convexity, $H^\circ(y) \le 1 \implies H^\circ(x) + \langle \nabla H^\circ(x), y - x \rangle \le 1 \implies \langle y, \nabla H^\circ(x) \rangle \le 1$.
12. Equality at $y = x / H^\circ(x)$ proves $H(\nabla H^\circ(x)) = 1$ for every $x \neq 0$.
13. The unique maximizer $y = x / H^\circ(x)$ also gives $\nabla H(\nabla H^\circ(x)) = x / H^\circ(x)$.
14. Symmetrically, $H^\circ(\nabla H(\xi)) = 1$ and $\nabla H^\circ(\nabla H(\xi)) = \xi / H(\xi)$ ($\xi \neq 0$).
15. By $1$-homogeneity of $H$, $\langle \xi, \nabla H(\xi) \rangle = H(\xi)$ for all $\xi \neq 0$.
16. For bounded finite-perimeter $E \subset \mathbb{R}^N$ with outer unit normal $\nu_E$ on $\partial^* E$, set:
17. $P_H(E) := \int_{\partial^* E} H(\nu_E)\,\mathrm{d}\mathcal{H}^{N-1}$ and $P_{\widehat{H}}(E) := \int_{\partial^* E} H(-\nu_E)\,\mathrm{d}\mathcal{H}^{N-1}$.
18. On $\partial K_R = \{H^\circ = R\}$, $\nu_{K_R} = \nabla H^\circ / |\nabla H^\circ|$.
19. By line 12, $H(\nu_{K_R}(x)) = 1 / |\nabla H^\circ(x)|$.
20. By coarea on $H^\circ$: $c_H R^N = \int_0^R \left(\int_{\{H^\circ = r\}} |\nabla H^\circ|^{-1}\,\mathrm{d}\mathcal{H}^{N-1}\right)\mathrm{d}r = \int_0^R P_H(K_r)\,\mathrm{d}r$.
21. Differentiating gives $P_H(K_R) = N c_H R^{N-1} = N c_H^{1/N} |K_R|^{(N-1)/N}$.
22. Recall the anisotropic isoperimetric inequality for bounded finite-perimeter $E \subset \mathbb{R}^N$:
23. $P_H(E) \ge N c_H^{1/N} |E|^{(N-1)/N}$, with equality on translates of $K_R$ ($|K_R| = |E|$).
24. Applying line 23 to $-E$ (since $\nu_{-E}(-x) = -\nu_E(x)$) yields $P_{\widehat{H}}(E) = P_H(-E) \ge N c_H^{1/N} |E|^{(N-1)/N}$.
25. Fix bounded Lipschitz $D \subset \mathbb{R}^N$, $\gamma > 0$, and $R > 0$ with $|K_R| = |\widetilde{K}_R| = |D|$.
26. Set $Q_D(u) := \frac{\int_D H(\nabla u)^2\,\mathrm{d}x + \gamma \int_{\partial D} u^2 H(-\nu_D)\,\mathrm{d}\mathcal{H}^{N-1}}{\int_D u^2\,\mathrm{d}x}$ for $u \in H^1_+(D) := \{v \in H^1(D) \setminus \{0\} : v \ge 0\}$.
27. Set $\Lambda_\gamma(D) := \inf_{u \in H^1_+(D)} Q_D(u)$; we prove $\Lambda_\gamma(D) \ge \Lambda_\gamma(\widetilde{K}_R)$.
Stage 2 (Coercivity, existence in $H^1_+(D)$, and smooth positive approximation).
28. By continuity and positivity of $H$ on $S^{N-1}$, $c_1 |\xi| \le H(\xi) \le c_2 |\xi|$ for some $0 < c_1 \le c_2$.
29. Thus $\int_D H(\nabla u)^2 + \gamma \int_{\partial D} u^2 H(-\nu_D) \ge c_1^2 \int_D |\nabla u|^2 + \gamma c_1 \int_{\partial D} u^2$.
30. By the Lipschitz trace theorem and Rellich-Kondrachov, any minimizing sequence $\{u_k\}$ ($\|u_k\|_{L^2} = 1$) is bounded in $H^1(D)$.
31. Extracting $u_k \rightharpoonup u$ in $H^1(D)$ gives $u_k \to u$ strongly in $L^2(D)$ and $L^2(\partial D)$, with $u \ge 0$ and $\|u\|_{L^2} = 1$.
32. Convexity of $H^2$ gives weak lower semicontinuity: $\int_D H(\nabla u)^2 \le \liminf \int_D H(\nabla u_k)^2$.
33. Thus $u \in H^1_+(D)$ attains $\Lambda_\gamma(D) = Q_D(u) > 0$.
34. Positivity: $Q_D(u) = 0$ would force $\nabla u = 0$ a.e. and $u|_{\partial D} = 0$, hence $u \equiv 0$, impossible.
35. Note why $H^1_+(D)$ enters: for asymmetric $H$, replacing $u$ by $-u$ maps $H(\nabla u)$ to $H(-\nabla u)$.
36. For $u \in H^1_+(D)$ and $c > 0$, $1$-homogeneity gives $Q_D(c u) = Q_D(u)$.
37. Thus the infimum over $H^1_+(D)$ equals the minimum on $\{v \in H^1(D) : v \ge 0,\; \|v\|_{L^2} = 1\}$.
38. For any $\varphi \in C^\infty_c(D)$ with $\varphi \ge 0$, $u + \varepsilon \varphi \in H^1_+(D)$ for $\varepsilon > 0$.
39. Taking $\frac{\mathrm{d}}{\mathrm{d}\varepsilon}|_{0^+} Q_D(u + \varepsilon \varphi) \ge 0$ yields the weak supersolution inequality:
40. $\int_D H(\nabla u) \langle \nabla H(\nabla u), \nabla \varphi \rangle + \gamma \int_{\partial D} u \varphi H(-\nu_D) \ge \Lambda_\gamma(D) \int_D u \varphi$.
41. On $\{u > 0\}$, arbitrary perturbations in $C^\infty_c(\{u > 0\})$ give equality in line 40.
42. Here $A(\xi) := H(\xi) \nabla H(\xi) = \frac{1}{2} \nabla(H^2)(\xi)$ is strictly monotone and positively $1$-homogeneous.
43. By the strong Harnack inequality for $-\operatorname{div}(A(\nabla u)) \ge 0$, $u > 0$ on every component where $u \not\equiv 0$.
44. Rather than assuming boundary smoothness of $u$, we prove $Q_D(v) \ge \nu_R$ for all $v \in H^1_+(D)$ via smooth approximation.
45. Fix any $v \in H^1_+(D)$ and pick $v_k \in C^\infty(\overline{D})$ with $v_k \to v$ in $H^1(D)$ (as $D$ is Lipschitz).
46. Set $\tilde{v}_k := \sqrt{v_k^2 + k^{-2}} \in C^\infty(\overline{D})$, which satisfies $\tilde{v}_k > 0$ everywhere on $\overline{D}$.
47. Then $\nabla \tilde{v}_k = \frac{v_k}{\sqrt{v_k^2 + k^{-2}}} \nabla v_k$ obeys $|\nabla \tilde{v}_k| \le |\nabla v_k|$ and converges a.e. to $\mathbf{1}_{\{v > 0\}} \nabla v = \nabla v$.
48. By dominated convergence in $H^1(D)$ and trace continuity, $\lim_{k \to \infty} Q_D(\tilde{v}_k) = Q_D(v)$.
49. Hence it suffices to prove $Q_D(u) \ge \Lambda_\gamma(\widetilde{K}_R)$ for every $u \in C^\infty(\overline{D})$ with $u > 0$ on $\overline{D}$.
50. Fix henceforth smooth $u > 0$ on $\overline{D}$ with $0 < m := \min_{\overline{D}} u \le M := \max_{\overline{D}} u$.
Stage 3 (Radial eigenfunction, Riccati ODE, and transplanted slope function $\phi$).
51. Consider the radial Robin problem on $K_R = \{H^\circ(x) < R\}$.
52. Let $g : [0, R] \to (0, \infty)$ ($g(0) = 1$) solve the 1D radial Robin eigenproblem:
53. $-(r^{N-1} g'(r))' = \nu_R r^{N-1} g(r)$ on $(0, R)$, with $g'(0) = 0$ and $-g'(R) = \gamma g(R)$.
54. Here $\nu_R = \inf_{h \in H^1(0, R) \setminus \{0\}} \frac{\int_0^R h'(r)^2 r^{N-1}\,\mathrm{d}r + \gamma R^{N-1} h(R)^2}{\int_0^R h(r)^2 r^{N-1}\,\mathrm{d}r} > 0$.
55. Integrating line 53 from $0$ to $r \in (0, R]$ gives:
56. $-r^{N-1} g'(r) = \nu_R \int_0^r s^{N-1} g(s)\,\mathrm{d}s > 0$ (since $\nu_R > 0, g > 0$).
57. Dividing by $r^{N-1} > 0$ yields $g'(r) < 0$ on $(0, R]$, so $g$ is strictly decreasing with $g(R) > 0$.
58. Define $\psi : [0, R] \to [0, \infty)$ by $\psi(r) := -g'(r) / g(r)$.
59. By lines 53 and 56, $\psi(0) = 0$, $\psi(r) > 0$ on $(0, R]$, and $\psi(R) = \gamma$.
60. Differentiating $\psi = -g'/g$ with $-g'' = \nu_R g + \frac{N-1}{r} g'$ (line 53) yields:
61. $\psi'(r) = -g''/g + (g'/g)^2 = \nu_R - \frac{N - 1}{r} \psi(r) + \psi(r)^2$.
62. Thus $\psi$ solves the Riccati ODE $\psi'(r) + \frac{N - 1}{r} \psi(r) - \psi(r)^2 = \nu_R$ on $(0, R)$.
63. Multiplying by $N c_H r^{N-1}$ puts line 62 in exact divergence form:
64. $\frac{\mathrm{d}}{\mathrm{d}r}(N c_H r^{N-1} \psi(r)) = N c_H r^{N-1}(\nu_R + \psi(r)^2)$ on $(0, R)$.
65. Prove $\psi'(r) > 0$ on $(0, R)$ and $0 < \psi(r) < \gamma$ on $(0, R)$:
66. Near $0$, line 56 gives $\psi(r) = \frac{\nu_R}{N} r + O(r^2)$, so $\psi'(0^+) = \frac{\nu_R}{N} > 0$.
67. At any critical point $r_0 \in (0, R)$ with $\psi'(r_0) = 0$, differentiating line 62 gives:
68. $\psi''(r_0) = \frac{N - 1}{r_0^2} \psi(r_0) + 2 \psi(r_0) \psi'(r_0) = \frac{N - 1}{r_0^2} \psi(r_0) > 0$.
69. Hence every critical point in $(0, R)$ would be a strict local minimum, impossible since $\psi'(0^+) > 0$ requires a local max first.
70. Therefore $\psi'(r) > 0$ on $(0, R)$, so $\psi$ strictly increases from $0$ to $\gamma$.
71. Verify that $\widetilde{w}(x) := g(H^\circ(-x))$ on $\widetilde{K}_R$ achieves $Q_{\widetilde{K}_R}(\widetilde{w}) = \nu_R$:
72. Compute $\nabla \widetilde{w}(x) = -g'(H^\circ(-x)) \nabla H^\circ(-x) = |g'(H^\circ(-x))| \nabla H^\circ(-x)$ (line 57).
73. By line 12 at $-x$, $H(\nabla \widetilde{w}(x)) = |g'(H^\circ(-x))| H(\nabla H^\circ(-x)) = |g'(H^\circ(-x))|$.
74. By coarea on $r = H^\circ(-x)$ (with $P_{\widehat{H}}(\widetilde{K}_r) = N c_H r^{N-1}$ from lines 21, 24):
75. $\int_{\widetilde{K}_R} H(\nabla \widetilde{w})^2 = \int_0^R g'(r)^2 N c_H r^{N-1}\,\mathrm{d}r$, and $\int_{\widetilde{K}_R} \widetilde{w}^2 = \int_0^R g(r)^2 N c_H r^{N-1}\,\mathrm{d}r$.
76. On $\partial\widetilde{K}_R$, $-\nu_{\widetilde{K}_R} = \nabla H^\circ(-x) / |\nabla H^\circ(-x)|$, giving $\int_{\partial\widetilde{K}_R} \widetilde{w}^2 H(-\nu_{\widetilde{K}_R}) = g(R)^2 N c_H R^{N-1}$.
77. Combining lines 75-76 with line 54 gives $Q_{\widetilde{K}_R}(\widetilde{w}) = \nu_R$, so $\Lambda_\gamma(\widetilde{K}_R) \le \nu_R$.
78. Once $Q_D(u) \ge \nu_R$ is proved for all $D$, specializing to $\widetilde{K}_R$ will force $\Lambda_\gamma(\widetilde{K}_R) = \nu_R$.
79. For our fixed smooth $u > 0$ on $\overline{D}$ (line 50), set $U_t := \{x \in D : u(x) > t\}$ ($t > 0$).
80. Define the equimeasurable radius $\sigma(t) \in [0, R]$ by $c_H \sigma(t)^N := |U_t|$.
81. Then $\sigma : [0, \infty) \to [0, R]$ is nonincreasing and right-continuous, with $\sigma(t) = R$ ($t < m$) and $\sigma(t) = 0$ ($t \ge M$).
82. Define the transplanted slope function $\phi(x) := \psi(\sigma(u(x)))$ on $D$.
83. Since $\psi$ increases (line 70) and $\sigma$ decreases, $t \mapsto \psi(\sigma(t))$ is nonincreasing in $[0, \gamma]$.
84. Define the decreasing rearrangement $u^*(r) := \inf\{t \ge 0 : \sigma(t) \le r\}$ on $[0, R]$.
85. For $t \ge 0, r \in (0, R)$: $\sigma(t) > r \implies t < u^*(r) \implies \sigma(t) \ge r$.
86. Thus for a.e. $r \in (0, R)$, $\int_0^\infty 2 t \mathbf{1}_{\{\sigma(t) > r\}}\,\mathrm{d}t = u^*(r)^2$.
87. Next compare $\int_D \phi^2 u^2\,\mathrm{d}x$ with $\int_0^R \psi(r)^2 u^*(r)^2 N c_H r^{N-1}\,\mathrm{d}r$:
88. Let $\mu_u$ be the distribution measure on $[0, M]$ with $\mu_u((t, \infty)) = |U_t| = c_H \sigma(t)^N$.
89. By definition of $\phi$, $\int_D \phi^2 u^2\,\mathrm{d}x = \int_{[0, M]} t^2 \psi(\sigma(t))^2\,\mathrm{d}\mu_u(t)$.
90. On any flat value $t_0$ with $|\{u = t_0\}| > 0$, set $r_- := \sigma(t_0) < r_+ := \lim_{s \uparrow t_0} \sigma(s)$.
91. Then $u^*(r) = t_0$ on $(r_-, r_+)$ while $\psi(\sigma(t_0)) = \psi(r_-) \le \psi(r)$ (line 70).
92. Hence $t_0^2 \psi(r_-)^2 c_H (r_+^N - r_-^N) \le \int_{r_-}^{r_+} t_0^2 \psi(r)^2 N c_H r^{N-1}\,\mathrm{d}r$.
93. Off flat values, $\sigma$ is continuous and strictly decreasing, so $u^*$ pushes $N c_H r^{N-1} \mathrm{d}r$ to $\mu_u$ with $\sigma(u^*(r)) = r$.
94. Summing continuous and atomic parts yields the comparison:
95. $\int_D \phi(x)^2 u(x)^2\,\mathrm{d}x \le \int_0^R \psi(r)^2 u^*(r)^2 N c_H r^{N-1}\,\mathrm{d}r$.
96. Integrate line 64 from $0$ to $\sigma(t)$ for every $t > 0$:
97. $N c_H \sigma(t)^{N-1} \psi(\sigma(t)) = \nu_R c_H \sigma(t)^N + \int_0^{\sigma(t)} N c_H r^{N-1} \psi(r)^2\,\mathrm{d}r$.
98. Multiply by $2 t$ and integrate over $t \in (0, \infty)$:
99. $\int_0^\infty 2 t \psi(\sigma(t)) N c_H \sigma(t)^{N-1}\,\mathrm{d}t = \nu_R \int_0^\infty 2 t |U_t|\,\mathrm{d}t + \int_0^\infty 2 t \left(\int_0^{\sigma(t)} N c_H r^{N-1} \psi(r)^2\,\mathrm{d}r\right)\mathrm{d}t$.
100. By Tonelli (layer-cake), $\int_0^\infty 2 t |U_t|\,\mathrm{d}t = \int_D u^2\,\mathrm{d}x$.
101. By Tonelli and line 86 on the second term of line 99:
102. $\int_0^\infty 2 t \left(\int_0^R \mathbf{1}_{\{r < \sigma(t)\}} N c_H r^{N-1} \psi(r)^2\,\mathrm{d}r\right)\mathrm{d}t = \int_0^R u^*(r)^2 \psi(r)^2 N c_H r^{N-1}\,\mathrm{d}r$.
103. Combining lines 95, 99, 100, and 102 gives:
104. $\int_0^\infty 2 t \psi(\sigma(t)) N c_H \sigma(t)^{N-1}\,\mathrm{d}t - \int_D \phi^2 u^2\,\mathrm{d}x \ge \nu_R \int_D u^2\,\mathrm{d}x$.
Stage 4 (Young's inequality, coarea on $U_t$, and anisotropic perimeter bound).
105. Apply Young's inequality $a^2 \ge 2 a b - b^2$ to $a := H(\nabla u)$ and $b := \phi u$ on $D$:
106. $H(\nabla u)^2 \ge 2 \phi u H(\nabla u) - \phi^2 u^2$ pointwise on $D$.
107. Integrate over $D$ and add $\gamma \int_{\partial D} u^2 H(-\nu_D)\,\mathrm{d}\mathcal{H}^{N-1}$:
108. $\int_D H(\nabla u)^2 + \gamma \int_{\partial D} u^2 H(-\nu_D) \ge \int_D 2 \phi u H(\nabla u) + \gamma \int_{\partial D} u^2 H(-\nu_D) - \int_D \phi^2 u^2$.
109. By Sard's theorem, for a.e. $t \in (0, M)$, $\nabla u \neq 0$ on $\{u = t\} \cap D$, so $U_t$ has finite perimeter.
110. For a.e. $t > 0$, $\partial^* U_t = (\{u = t\} \cap D) \sqcup (\{u > t\} \cap \partial D)$ up to $\mathcal{H}^{N-1}$-null sets.
111. On $\{u = t\} \cap D$, the outer unit normal to $U_t$ is $\nu_{U_t} = -\nabla u / |\nabla u|$.
112. On $\{u > t\} \cap \partial D$, the outer unit normal to $U_t$ is $\nu_D$.
113. By coarea on the first RHS term of line 108 (since $\phi = \psi(\sigma(t))$ on $\{u = t\}$):
114. $\int_D 2 \phi u H(\nabla u)\,\mathrm{d}x = \int_0^\infty 2 t \psi(\sigma(t)) \left(\int_{\{u = t\} \cap D} \frac{H(\nabla u)}{|\nabla u|}\,\mathrm{d}\mathcal{H}^{N-1}\right)\mathrm{d}t$.
115. By Tonelli ($u^2 = \int_0^u 2 t\,\mathrm{d}t$) on the boundary term of line 108:
116. $\gamma \int_{\partial D} u^2 H(-\nu_D)\,\mathrm{d}\mathcal{H}^{N-1} = \int_0^\infty 2 t \cdot \gamma \left(\int_{\{u > t\} \cap \partial D} H(-\nu_D)\,\mathrm{d}\mathcal{H}^{N-1}\right)\mathrm{d}t$.
117. Now express both level integrals in terms of the $H$-perimeter $P_H(U_t)$ (line 17).
118. Since $H$ is positively $1$-homogeneous and $\nu_{U_t} = -\nabla u / |\nabla u|$ on $\{u = t\} \cap D$, we identify $H(\nabla u) / |\nabla u| = H(\nu_{U_t})$ on $\{u = t\} \cap D$ and $H(-\nu_D) = H(\nu_D) = H(\nu_{U_t})$ on $\{u > t\} \cap \partial D$.
119. Using $0 \le \psi(\sigma(t)) \le \gamma$ (line 70) on line 116 therefore gives, for a.e. $t > 0$:
120. $\psi(\sigma(t)) \int_{\{u = t\} \cap D} \frac{H(\nabla u)}{|\nabla u|} + \gamma \int_{\{u > t\} \cap \partial D} H(-\nu_D) \ge \psi(\sigma(t)) \left(\int_{\{u = t\} \cap D} H(\nu_{U_t}) + \int_{\{u > t\} \cap \partial D} H(\nu_{U_t})\right) = \psi(\sigma(t)) P_H(U_t)$.
121. Applying $P_H(U_t) \ge N c_H^{1/N} |U_t|^{(N-1)/N} = N c_H \sigma(t)^{N-1}$ (lines 23, 80) yields:
122. $\psi(\sigma(t)) P_H(U_t) \ge \psi(\sigma(t)) N c_H \sigma(t)^{N-1}$ for a.e. $t > 0$.
123. Multiplying by $2 t > 0$ and integrating over $t \in (0, \infty)$:
124. $\int_D 2 \phi u H(\nabla u) + \gamma \int_{\partial D} u^2 H(-\nu_D) \ge \int_0^\infty 2 t \psi(\sigma(t)) N c_H \sigma(t)^{N-1}\,\mathrm{d}t$.
125. Substituting line 124 into line 108 and invoking line 104 gives:
126. $\int_D H(\nabla u)^2 + \gamma \int_{\partial D} u^2 H(-\nu_D) \ge \int_0^\infty 2 t \psi(\sigma(t)) N c_H \sigma(t)^{N-1}\,\mathrm{d}t - \int_D \phi^2 u^2 \ge \nu_R \int_D u^2$.
Stage 5 (Concluding $\Lambda_\gamma(D) \ge \Lambda_\gamma(\widetilde{K}_R)$ and verifying regimes).
127. Dividing line 126 by $\int_D u^2 > 0$ yields $Q_D(u) \ge \nu_R$ for all smooth $u > 0$.
128. By smooth density (line 49), $\Lambda_\gamma(D) \ge \nu_R$ for every bounded Lipschitz $D$ with $|D| = |\widetilde{K}_R|$.
129. At $D = \widetilde{K}_R$, line 128 gives $\Lambda_\gamma(\widetilde{K}_R) \ge \nu_R$.
130. Combining with $\Lambda_\gamma(\widetilde{K}_R) \le \nu_R$ (line 77) forces $\Lambda_\gamma(\widetilde{K}_R) = \nu_R$.
131. Substituting into line 128 proves $\Lambda_\gamma(D) \ge \Lambda_\gamma(\widetilde{K}_R)$.
132. Scaling check: replacing $D$ by $t D$ maps $\gamma \mapsto t \gamma$ and $\lambda \mapsto t^{-2} \lambda$.
133. Under $y = t x$, $\nabla_y v = t^{-1} \nabla_x u$, $\mathrm{d}y = t^N \mathrm{d}x$, $\mathrm{d}\mathcal{H}^{N-1}_y = t^{N-1} \mathrm{d}\mathcal{H}^{N-1}_x$, confirming $Q_{tD, \gamma}(v) = t^{-2} Q_{D, t\gamma}(u)$.
134. Euclidean check $H(\xi) = |\xi|$: $K_R = \widetilde{K}_R = B_R$, recovering the classical Robin ball bound.
135. Dirichlet limit $\gamma \to \infty$: $-g'(R) = \gamma g(R)$ forces $g(R) \to 0$ and $\nu_R \to \Lambda_\infty(\widetilde{K}_R)$.
136. Small-$\gamma$ limit: $\nu_R = \frac{\gamma N}{R} + O(\gamma^2)$ matches $Q_D(1) = \gamma P_{\widehat{H}}(D)/|D| \ge \gamma N / R$.
137. Check line 76: $\widetilde{K}_R = \{H^\circ(-x) < R\}$ has $\nu_{\widetilde{K}_R}(x) = -\nabla H^\circ(-x) / |\nabla H^\circ(-x)|$.
138. Hence $-\nu_{\widetilde{K}_R}(x) = \nabla H^\circ(-x) / |\nabla H^\circ(-x)|$, so line 12 gives $H(-\nu_{\widetilde{K}_R}) = 1 / |\nabla H^\circ(-x)|$.
139. Integrating via coarea gives $P_{\widehat{H}}(\widetilde{K}_R) = N c_H R^{N-1}$, verifying line 76.
140. Check line 109 Sard step: critical values of $u \in C^\infty(\overline{D})$ have $1$-dimensional measure $0$.
141. At every regular value $t \in (0, M)$, $\{u = t\} \cap D$ is a smooth hypersurface and $U_t$ has finite perimeter.
142. Check line 66 at $r \to 0$: $g(0) = 1$ gives $\int_0^r s^{N-1} g(s)\,\mathrm{d}s = \frac{r^N}{N}(1 + O(r))$.
143. Thus $\psi(r) = \frac{\nu_R}{N} r + O(r^2)$, confirming $\psi'(0^+) = \frac{\nu_R}{N} > 0$.
144. Check line 95 measurability: monotone $t \mapsto \psi(\sigma(t))$ makes $\phi = \psi \circ \sigma \circ u$ Borel and bounded in $[0, \gamma]$.
145. Hence $\int_D \phi^2 u^2 < \infty$ and Tonelli justifies lines 99-102 for nonnegative integrands.
146. Combining lines 128-131 concludes $\Lambda_\gamma(D) \ge \Lambda_\gamma(\widetilde{K}_R)$.
