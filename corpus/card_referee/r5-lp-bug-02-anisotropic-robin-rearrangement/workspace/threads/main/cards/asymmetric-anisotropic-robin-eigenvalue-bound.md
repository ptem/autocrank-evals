+++
title = "Isoperimetric lower bound for the principal asymmetric anisotropic Robin eigenvalue"
kind = "claim"
+++

## Statement

Let $F : \mathbb{R}^N \to [0, \infty)$ ($N \ge 2$) be a smooth, strongly convex, positively $1$-homogeneous norm (not necessarily symmetric), with dual norm $F^\circ(x) := \sup_{F(\xi) \le 1} \langle x, \xi \rangle$. For any bounded Lipschitz domain $\Omega \subset \mathbb{R}^N$ and $\beta > 0$, define the positive-cone Robin eigenvalue $\lambda_\beta(\Omega) := \inf\!\left\{\frac{\int_\Omega F(\nabla u)^2\,\mathrm{d}x + \beta \int_{\partial\Omega} u^2 F(-\nu_\Omega)\,\mathrm{d}\mathcal{H}^{N-1}}{\int_\Omega u^2\,\mathrm{d}x} : u \in H^1(\Omega) \setminus \{0\},\; u \ge 0\right\}$, where $\nu_\Omega$ is the outer unit normal to $\partial\Omega$. Then $\lambda_\beta(\Omega) \ge \lambda_\beta(\widetilde{\mathcal{W}}_R)$, where $\widetilde{\mathcal{W}}_R := \{x \in \mathbb{R}^N : F^\circ(-x) < R\}$ has volume $|\widetilde{\mathcal{W}}_R| = |\Omega|$.

## Proof

Stage 1 (Asymmetric convex norm, polar dual, support ball, and perimeter).
1. Let $F : \mathbb{R}^N \to [0, \infty)$ ($N \ge 2$) be smooth on $\mathbb{R}^N \setminus \{0\}$, strongly convex, positively $1$-homogeneous.
2. Thus $F(t \xi) = t F(\xi)$ ($t > 0$), $F(\xi) > 0$ ($\xi \neq 0$), and $D^2(F^2) > 0$ on $\mathbb{R}^N \setminus \{0\}$.
3. Note $F$ is NOT assumed symmetric; define the reflected norm $\widetilde{F}(\xi) := F(-\xi)$.
4. Define the polar dual $F^\circ(x) := \sup\{\langle x, \xi \rangle : F(\xi) \le 1\}$ on $\mathbb{R}^N$.
5. Then $F^\circ$ is positively $1$-homogeneous, convex, positive, and smooth on $\mathbb{R}^N \setminus \{0\}$.
6. By bipolarity, $F(\xi) = \sup\{\langle x, \xi \rangle : F^\circ(x) \le 1\}$ for all $\xi \in \mathbb{R}^N$.
7. Define the unit support ball $\mathcal{W} := \{F^\circ(x) < 1\}$, with volume $\kappa_F := |\mathcal{W}| > 0$.
8. For $R > 0$, set $\mathcal{W}_R := \{F^\circ(x) < R\}$ and $\widetilde{\mathcal{W}}_R := -\mathcal{W}_R = \{F^\circ(-x) < R\}$.
9. Since $x \mapsto -x$ preserves volume, $|\mathcal{W}_R| = |\widetilde{\mathcal{W}}_R| = \kappa_F R^N$.
10. By $1$-homogeneity of $F^\circ$, $\langle x, \nabla F^\circ(x) \rangle = F^\circ(x)$ for $x \neq 0$.
11. By convexity, $F^\circ(y) \le 1 \implies F^\circ(x) + \langle \nabla F^\circ(x), y - x \rangle \le 1 \implies \langle y, \nabla F^\circ(x) \rangle \le 1$.
12. Equality at $y = x / F^\circ(x)$ proves $F(\nabla F^\circ(x)) = 1$ for every $x \neq 0$.
13. The unique maximizer $y = x / F^\circ(x)$ also gives $\nabla F(\nabla F^\circ(x)) = x / F^\circ(x)$.
14. Symmetrically, $F^\circ(\nabla F(\xi)) = 1$ and $\nabla F^\circ(\nabla F(\xi)) = \xi / F(\xi)$ ($\xi \neq 0$).
15. By $1$-homogeneity of $F$, $\langle \xi, \nabla F(\xi) \rangle = F(\xi)$ for all $\xi \neq 0$.
16. For bounded finite-perimeter $E \subset \mathbb{R}^N$ with outer unit normal $\nu_E$ on $\partial^* E$, set:
17. $P_F(E) := \int_{\partial^* E} F(\nu_E)\,\mathrm{d}\mathcal{H}^{N-1}$ and $P_{\widetilde{F}}(E) := \int_{\partial^* E} F(-\nu_E)\,\mathrm{d}\mathcal{H}^{N-1}$.
18. On $\partial\mathcal{W}_R = \{F^\circ = R\}$, $\nu_{\mathcal{W}_R} = \nabla F^\circ / |\nabla F^\circ|$.
19. By line 12, $F(\nu_{\mathcal{W}_R}(x)) = 1 / |\nabla F^\circ(x)|$.
20. By coarea on $F^\circ$: $\kappa_F R^N = \int_0^R \left(\int_{\{F^\circ = r\}} |\nabla F^\circ|^{-1}\,\mathrm{d}\mathcal{H}^{N-1}\right)\mathrm{d}r = \int_0^R P_F(\mathcal{W}_r)\,\mathrm{d}r$.
21. Differentiating gives $P_F(\mathcal{W}_R) = N \kappa_F R^{N-1} = N \kappa_F^{1/N} |\mathcal{W}_R|^{(N-1)/N}$.
22. Recall the anisotropic isoperimetric inequality for bounded finite-perimeter $E \subset \mathbb{R}^N$:
23. $P_F(E) \ge N \kappa_F^{1/N} |E|^{(N-1)/N}$, with equality on translates of $\mathcal{W}_R$ ($|\mathcal{W}_R| = |E|$).
24. Applying line 23 to $-E$ (since $\nu_{-E}(-x) = -\nu_E(x)$) yields $P_{\widetilde{F}}(E) = P_F(-E) \ge N \kappa_F^{1/N} |E|^{(N-1)/N}$.
25. Fix bounded Lipschitz $\Omega \subset \mathbb{R}^N$, $\beta > 0$, and $R > 0$ with $|\mathcal{W}_R| = |\widetilde{\mathcal{W}}_R| = |\Omega|$.
26. Set $Q_\Omega(u) := \frac{\int_\Omega F(\nabla u)^2\,\mathrm{d}x + \beta \int_{\partial\Omega} u^2 F(-\nu_\Omega)\,\mathrm{d}\mathcal{H}^{N-1}}{\int_\Omega u^2\,\mathrm{d}x}$ for $u \in H^1_+(\Omega) := \{v \in H^1(\Omega) \setminus \{0\} : v \ge 0\}$.
27. Set $\lambda_\beta(\Omega) := \inf_{u \in H^1_+(\Omega)} Q_\Omega(u)$; we prove $\lambda_\beta(\Omega) \ge \lambda_\beta(\widetilde{\mathcal{W}}_R)$.
Stage 2 (Coercivity, existence in $H^1_+(\Omega)$, and smooth positive approximation).
28. By continuity and positivity of $F$ on $S^{N-1}$, $c_1 |\xi| \le F(\xi) \le c_2 |\xi|$ for some $0 < c_1 \le c_2$.
29. Thus $\int_\Omega F(\nabla u)^2 + \beta \int_{\partial\Omega} u^2 F(-\nu_\Omega) \ge c_1^2 \int_\Omega |\nabla u|^2 + \beta c_1 \int_{\partial\Omega} u^2$.
30. By the Lipschitz trace theorem and Rellich-Kondrachov, any minimizing sequence $\{u_k\}$ ($\|u_k\|_{L^2} = 1$) is bounded in $H^1(\Omega)$.
31. Extracting $u_k \rightharpoonup u$ in $H^1(\Omega)$ gives $u_k \to u$ strongly in $L^2(\Omega)$ and $L^2(\partial\Omega)$, with $u \ge 0$ and $\|u\|_{L^2} = 1$.
32. Convexity of $F^2$ gives weak lower semicontinuity: $\int_\Omega F(\nabla u)^2 \le \liminf \int_\Omega F(\nabla u_k)^2$.
33. Thus $u \in H^1_+(\Omega)$ attains $\lambda_\beta(\Omega) = Q_\Omega(u) > 0$.
34. Positivity: $Q_\Omega(u) = 0$ would force $\nabla u = 0$ a.e. and $u|_{\partial\Omega} = 0$, hence $u \equiv 0$, impossible.
35. Note why $H^1_+(\Omega)$ enters: for asymmetric $F$, replacing $u$ by $-u$ maps $F(\nabla u)$ to $F(-\nabla u)$.
36. For $u \in H^1_+(\Omega)$ and $c > 0$, $1$-homogeneity gives $Q_\Omega(c u) = Q_\Omega(u)$.
37. Thus the infimum over $H^1_+(\Omega)$ equals the minimum on $\{v \in H^1(\Omega) : v \ge 0,\; \|v\|_{L^2} = 1\}$.
38. For any $\varphi \in C^\infty_c(\Omega)$ with $\varphi \ge 0$, $u + \varepsilon \varphi \in H^1_+(\Omega)$ for $\varepsilon > 0$.
39. Taking $\frac{\mathrm{d}}{\mathrm{d}\varepsilon}|_{0^+} Q_\Omega(u + \varepsilon \varphi) \ge 0$ yields the weak supersolution inequality:
40. $\int_\Omega F(\nabla u) \langle \nabla F(\nabla u), \nabla \varphi \rangle + \beta \int_{\partial\Omega} u \varphi F(-\nu_\Omega) \ge \lambda_\beta(\Omega) \int_\Omega u \varphi$.
41. On $\{u > 0\}$, arbitrary perturbations in $C^\infty_c(\{u > 0\})$ give equality in line 40.
42. Here $A(\xi) := F(\xi) \nabla F(\xi) = \frac{1}{2} \nabla(F^2)(\xi)$ is strictly monotone and positively $1$-homogeneous.
43. By the strong Harnack inequality for $-\operatorname{div}(A(\nabla u)) \ge 0$, $u > 0$ on every component where $u \not\equiv 0$.
44. Rather than assuming boundary smoothness of $u$, we prove $Q_\Omega(v) \ge \mu_R$ for all $v \in H^1_+(\Omega)$ via smooth approximation.
45. Fix any $v \in H^1_+(\Omega)$ and pick $v_k \in C^\infty(\overline{\Omega})$ with $v_k \to v$ in $H^1(\Omega)$ (as $\Omega$ is Lipschitz).
46. Set $\tilde{v}_k := \sqrt{v_k^2 + k^{-2}} \in C^\infty(\overline{\Omega})$, which satisfies $\tilde{v}_k > 0$ everywhere on $\overline{\Omega}$.
47. Then $\nabla \tilde{v}_k = \frac{v_k}{\sqrt{v_k^2 + k^{-2}}} \nabla v_k$ obeys $|\nabla \tilde{v}_k| \le |\nabla v_k|$ and converges a.e. to $\mathbf{1}_{\{v > 0\}} \nabla v = \nabla v$.
48. By dominated convergence in $H^1(\Omega)$ and trace continuity, $\lim_{k \to \infty} Q_\Omega(\tilde{v}_k) = Q_\Omega(v)$.
49. Hence it suffices to prove $Q_\Omega(u) \ge \lambda_\beta(\widetilde{\mathcal{W}}_R)$ for every $u \in C^\infty(\overline{\Omega})$ with $u > 0$ on $\overline{\Omega}$.
50. Fix henceforth smooth $u > 0$ on $\overline{\Omega}$ with $0 < m := \min_{\overline{\Omega}} u \le M := \max_{\overline{\Omega}} u$.
Stage 3 (Radial eigenfunction, Riccati ODE, and transplanted slope function $\phi$).
51. Consider the radial Robin problem on $\mathcal{W}_R = \{F^\circ(x) < R\}$.
52. Let $g : [0, R] \to (0, \infty)$ ($g(0) = 1$) solve the 1D radial Robin eigenproblem:
53. $-(r^{N-1} g'(r))' = \mu_R r^{N-1} g(r)$ on $(0, R)$, with $g'(0) = 0$ and $-g'(R) = \beta g(R)$.
54. Here $\mu_R = \inf_{h \in H^1(0, R) \setminus \{0\}} \frac{\int_0^R h'(r)^2 r^{N-1}\,\mathrm{d}r + \beta R^{N-1} h(R)^2}{\int_0^R h(r)^2 r^{N-1}\,\mathrm{d}r} > 0$.
55. Integrating line 53 from $0$ to $r \in (0, R]$ gives:
56. $-r^{N-1} g'(r) = \mu_R \int_0^r s^{N-1} g(s)\,\mathrm{d}s > 0$ (since $\mu_R > 0, g > 0$).
57. Dividing by $r^{N-1} > 0$ yields $g'(r) < 0$ on $(0, R]$, so $g$ is strictly decreasing with $g(R) > 0$.
58. Define $\psi : [0, R] \to [0, \infty)$ by $\psi(r) := -g'(r) / g(r)$.
59. By lines 53 and 56, $\psi(0) = 0$, $\psi(r) > 0$ on $(0, R]$, and $\psi(R) = \beta$.
60. Differentiating $\psi = -g'/g$ with $-g'' = \mu_R g + \frac{N-1}{r} g'$ (line 53) yields:
61. $\psi'(r) = -g''/g + (g'/g)^2 = \mu_R - \frac{N - 1}{r} \psi(r) + \psi(r)^2$.
62. Thus $\psi$ solves the Riccati ODE $\psi'(r) + \frac{N - 1}{r} \psi(r) - \psi(r)^2 = \mu_R$ on $(0, R)$.
63. Multiplying by $N \kappa_F r^{N-1}$ puts line 62 in exact divergence form:
64. $\frac{\mathrm{d}}{\mathrm{d}r}(N \kappa_F r^{N-1} \psi(r)) = N \kappa_F r^{N-1}(\mu_R + \psi(r)^2)$ on $(0, R)$.
65. Prove $\psi'(r) > 0$ on $(0, R)$ and $0 < \psi(r) < \beta$ on $(0, R)$:
66. Near $0$, line 56 gives $\psi(r) = \frac{\mu_R}{N} r + O(r^2)$, so $\psi'(0^+) = \frac{\mu_R}{N} > 0$.
67. At any critical point $r_0 \in (0, R)$ with $\psi'(r_0) = 0$, differentiating line 62 gives:
68. $\psi''(r_0) = \frac{N - 1}{r_0^2} \psi(r_0) + 2 \psi(r_0) \psi'(r_0) = \frac{N - 1}{r_0^2} \psi(r_0) > 0$.
69. Hence every critical point in $(0, R)$ would be a strict local minimum, impossible since $\psi'(0^+) > 0$ requires a local max first.
70. Therefore $\psi'(r) > 0$ on $(0, R)$, so $\psi$ strictly increases from $0$ to $\beta$.
71. Verify that $\widetilde{w}(x) := g(F^\circ(-x))$ on $\widetilde{\mathcal{W}}_R$ achieves $Q_{\widetilde{\mathcal{W}}_R}(\widetilde{w}) = \mu_R$:
72. Compute $\nabla \widetilde{w}(x) = -g'(F^\circ(-x)) \nabla F^\circ(-x) = |g'(F^\circ(-x))| \nabla F^\circ(-x)$ (line 57).
73. By line 12 at $-x$, $F(\nabla \widetilde{w}(x)) = |g'(F^\circ(-x))| F(\nabla F^\circ(-x)) = |g'(F^\circ(-x))|$.
74. By coarea on $r = F^\circ(-x)$ (with $P_{\widetilde{F}}(\widetilde{\mathcal{W}}_r) = N \kappa_F r^{N-1}$ from lines 21, 24):
75. $\int_{\widetilde{\mathcal{W}}_R} F(\nabla \widetilde{w})^2 = \int_0^R g'(r)^2 N \kappa_F r^{N-1}\,\mathrm{d}r$, and $\int_{\widetilde{\mathcal{W}}_R} \widetilde{w}^2 = \int_0^R g(r)^2 N \kappa_F r^{N-1}\,\mathrm{d}r$.
76. On $\partial\widetilde{\mathcal{W}}_R$, $-\nu_{\widetilde{\mathcal{W}}_R} = \nabla F^\circ(-x) / |\nabla F^\circ(-x)|$, giving $\int_{\partial\widetilde{\mathcal{W}}_R} \widetilde{w}^2 F(-\nu_{\widetilde{\mathcal{W}}_R}) = g(R)^2 N \kappa_F R^{N-1}$.
77. Combining lines 75-76 with line 54 gives $Q_{\widetilde{\mathcal{W}}_R}(\widetilde{w}) = \mu_R$, so $\lambda_\beta(\widetilde{\mathcal{W}}_R) \le \mu_R$.
78. Once $Q_\Omega(u) \ge \mu_R$ is proved for all $\Omega$, specializing to $\widetilde{\mathcal{W}}_R$ will force $\lambda_\beta(\widetilde{\mathcal{W}}_R) = \mu_R$.
79. For our fixed smooth $u > 0$ on $\overline{\Omega}$ (line 50), set $U_t := \{x \in \Omega : u(x) > t\}$ ($t > 0$).
80. Define the equimeasurable radius $\rho(t) \in [0, R]$ by $\kappa_F \rho(t)^N := |U_t|$.
81. Then $\rho : [0, \infty) \to [0, R]$ is nonincreasing and right-continuous, with $\rho(t) = R$ ($t < m$) and $\rho(t) = 0$ ($t \ge M$).
82. Define the transplanted slope function $\phi(x) := \psi(\rho(u(x)))$ on $\Omega$.
83. Since $\psi$ increases (line 70) and $\rho$ decreases, $t \mapsto \psi(\rho(t))$ is nonincreasing in $[0, \beta]$.
84. Define the decreasing rearrangement $u^*(r) := \inf\{t \ge 0 : \rho(t) \le r\}$ on $[0, R]$.
85. For $t \ge 0, r \in (0, R)$: $\rho(t) > r \implies t < u^*(r) \implies \rho(t) \ge r$.
86. Thus for a.e. $r \in (0, R)$, $\int_0^\infty 2 t \mathbf{1}_{\{\rho(t) > r\}}\,\mathrm{d}t = u^*(r)^2$.
87. Next compare $\int_\Omega \phi^2 u^2\,\mathrm{d}x$ with $\int_0^R \psi(r)^2 u^*(r)^2 N \kappa_F r^{N-1}\,\mathrm{d}r$:
88. Let $\mu_u$ be the distribution measure on $[0, M]$ with $\mu_u((t, \infty)) = |U_t| = \kappa_F \rho(t)^N$.
89. By definition of $\phi$, $\int_\Omega \phi^2 u^2\,\mathrm{d}x = \int_{[0, M]} t^2 \psi(\rho(t))^2\,\mathrm{d}\mu_u(t)$.
90. On any flat value $t_0$ with $|\{u = t_0\}| > 0$, set $r_- := \rho(t_0) < r_+ := \lim_{s \uparrow t_0} \rho(s)$.
91. Then $u^*(r) = t_0$ on $(r_-, r_+)$ while $\psi(\rho(t_0)) = \psi(r_-) \le \psi(r)$ (line 70).
92. Hence $t_0^2 \psi(r_-)^2 \kappa_F (r_+^N - r_-^N) \le \int_{r_-}^{r_+} t_0^2 \psi(r)^2 N \kappa_F r^{N-1}\,\mathrm{d}r$.
93. Off flat values, $\rho$ is continuous and strictly decreasing, so $u^*$ pushes $N \kappa_F r^{N-1} \mathrm{d}r$ to $\mu_u$ with $\rho(u^*(r)) = r$.
94. Summing continuous and atomic parts yields the comparison:
95. $\int_\Omega \phi(x)^2 u(x)^2\,\mathrm{d}x \le \int_0^R \psi(r)^2 u^*(r)^2 N \kappa_F r^{N-1}\,\mathrm{d}r$.
96. Integrate line 64 from $0$ to $\rho(t)$ for every $t > 0$:
97. $N \kappa_F \rho(t)^{N-1} \psi(\rho(t)) = \mu_R \kappa_F \rho(t)^N + \int_0^{\rho(t)} N \kappa_F r^{N-1} \psi(r)^2\,\mathrm{d}r$.
98. Multiply by $2 t$ and integrate over $t \in (0, \infty)$:
99. $\int_0^\infty 2 t \psi(\rho(t)) N \kappa_F \rho(t)^{N-1}\,\mathrm{d}t = \mu_R \int_0^\infty 2 t |U_t|\,\mathrm{d}t + \int_0^\infty 2 t \left(\int_0^{\rho(t)} N \kappa_F r^{N-1} \psi(r)^2\,\mathrm{d}r\right)\mathrm{d}t$.
100. By Tonelli (layer-cake), $\int_0^\infty 2 t |U_t|\,\mathrm{d}t = \int_\Omega u^2\,\mathrm{d}x$.
101. By Tonelli and line 86 on the second term of line 99:
102. $\int_0^\infty 2 t \left(\int_0^R \mathbf{1}_{\{r < \rho(t)\}} N \kappa_F r^{N-1} \psi(r)^2\,\mathrm{d}r\right)\mathrm{d}t = \int_0^R u^*(r)^2 \psi(r)^2 N \kappa_F r^{N-1}\,\mathrm{d}r$.
103. Combining lines 95, 99, 100, and 102 gives:
104. $\int_0^\infty 2 t \psi(\rho(t)) N \kappa_F \rho(t)^{N-1}\,\mathrm{d}t - \int_\Omega \phi^2 u^2\,\mathrm{d}x \ge \mu_R \int_\Omega u^2\,\mathrm{d}x$.
Stage 4 (Young's inequality, coarea on $U_t$, and anisotropic perimeter bound).
105. Apply Young's inequality $a^2 \ge 2 a b - b^2$ to $a := F(\nabla u)$ and $b := \phi u$ on $\Omega$:
106. $F(\nabla u)^2 \ge 2 \phi u F(\nabla u) - \phi^2 u^2$ pointwise on $\Omega$.
107. Integrate over $\Omega$ and add $\beta \int_{\partial\Omega} u^2 F(-\nu_\Omega)\,\mathrm{d}\mathcal{H}^{N-1}$:
108. $\int_\Omega F(\nabla u)^2 + \beta \int_{\partial\Omega} u^2 F(-\nu_\Omega) \ge \int_\Omega 2 \phi u F(\nabla u) + \beta \int_{\partial\Omega} u^2 F(-\nu_\Omega) - \int_\Omega \phi^2 u^2$.
109. By Sard's theorem, for a.e. $t \in (0, M)$, $\nabla u \neq 0$ on $\{u = t\} \cap \Omega$, so $U_t$ has finite perimeter.
110. For a.e. $t > 0$, $\partial^* U_t = (\{u = t\} \cap \Omega) \sqcup (\{u > t\} \cap \partial\Omega)$ up to $\mathcal{H}^{N-1}$-null sets.
111. On $\{u = t\} \cap \Omega$, the outer unit normal to $U_t$ is $\nu_{U_t} = -\nabla u / |\nabla u|$.
112. On $\{u > t\} \cap \partial\Omega$, the outer unit normal to $U_t$ is $\nu_\Omega$.
113. By coarea on the first RHS term of line 108 (since $\phi = \psi(\rho(t))$ on $\{u = t\}$):
114. $\int_\Omega 2 \phi u F(\nabla u)\,\mathrm{d}x = \int_0^\infty 2 t \psi(\rho(t)) \left(\int_{\{u = t\} \cap \Omega} \frac{F(\nabla u)}{|\nabla u|}\,\mathrm{d}\mathcal{H}^{N-1}\right)\mathrm{d}t$.
115. By Tonelli ($u^2 = \int_0^u 2 t\,\mathrm{d}t$) on the boundary term of line 108:
116. $\beta \int_{\partial\Omega} u^2 F(-\nu_\Omega)\,\mathrm{d}\mathcal{H}^{N-1} = \int_0^\infty 2 t \cdot \beta \left(\int_{\{u > t\} \cap \partial\Omega} F(-\nu_\Omega)\,\mathrm{d}\mathcal{H}^{N-1}\right)\mathrm{d}t$.
117. Now express both level integrals in terms of the $F$-perimeter $P_F(U_t)$ (line 17).
118. Since $F$ is positively $1$-homogeneous and $\nu_{U_t} = -\nabla u / |\nabla u|$ on $\{u = t\} \cap \Omega$, we identify $F(\nabla u) / |\nabla u| = F(\nu_{U_t})$ on $\{u = t\} \cap \Omega$ and $F(-\nu_\Omega) = F(\nu_\Omega) = F(\nu_{U_t})$ on $\{u > t\} \cap \partial\Omega$.
119. Using $0 \le \psi(\rho(t)) \le \beta$ (line 70) on line 116 therefore gives, for a.e. $t > 0$:
120. $\psi(\rho(t)) \int_{\{u = t\} \cap \Omega} \frac{F(\nabla u)}{|\nabla u|} + \beta \int_{\{u > t\} \cap \partial\Omega} F(-\nu_\Omega) \ge \psi(\rho(t)) \left(\int_{\{u = t\} \cap \Omega} F(\nu_{U_t}) + \int_{\{u > t\} \cap \partial\Omega} F(\nu_{U_t})\right) = \psi(\rho(t)) P_F(U_t)$.
121. Applying $P_F(U_t) \ge N \kappa_F^{1/N} |U_t|^{(N-1)/N} = N \kappa_F \rho(t)^{N-1}$ (lines 23, 80) yields:
122. $\psi(\rho(t)) P_F(U_t) \ge \psi(\rho(t)) N \kappa_F \rho(t)^{N-1}$ for a.e. $t > 0$.
123. Multiplying by $2 t > 0$ and integrating over $t \in (0, \infty)$:
124. $\int_\Omega 2 \phi u F(\nabla u) + \beta \int_{\partial\Omega} u^2 F(-\nu_\Omega) \ge \int_0^\infty 2 t \psi(\rho(t)) N \kappa_F \rho(t)^{N-1}\,\mathrm{d}t$.
125. Substituting line 124 into line 108 and invoking line 104 gives:
126. $\int_\Omega F(\nabla u)^2 + \beta \int_{\partial\Omega} u^2 F(-\nu_\Omega) \ge \int_0^\infty 2 t \psi(\rho(t)) N \kappa_F \rho(t)^{N-1}\,\mathrm{d}t - \int_\Omega \phi^2 u^2 \ge \mu_R \int_\Omega u^2$.
Stage 5 (Concluding $\lambda_\beta(\Omega) \ge \lambda_\beta(\widetilde{\mathcal{W}}_R)$ and verifying regimes).
127. Dividing line 126 by $\int_\Omega u^2 > 0$ yields $Q_\Omega(u) \ge \mu_R$ for all smooth $u > 0$.
128. By smooth density (line 49), $\lambda_\beta(\Omega) \ge \mu_R$ for every bounded Lipschitz $\Omega$ with $|\Omega| = |\widetilde{\mathcal{W}}_R|$.
129. At $\Omega = \widetilde{\mathcal{W}}_R$, line 128 gives $\lambda_\beta(\widetilde{\mathcal{W}}_R) \ge \mu_R$.
130. Combining with $\lambda_\beta(\widetilde{\mathcal{W}}_R) \le \mu_R$ (line 77) forces $\lambda_\beta(\widetilde{\mathcal{W}}_R) = \mu_R$.
131. Substituting into line 128 proves $\lambda_\beta(\Omega) \ge \lambda_\beta(\widetilde{\mathcal{W}}_R)$.
132. Scaling check: replacing $\Omega$ by $t \Omega$ maps $\beta \mapsto t \beta$ and $\lambda \mapsto t^{-2} \lambda$.
133. Under $y = t x$, $\nabla_y v = t^{-1} \nabla_x u$, $\mathrm{d}y = t^N \mathrm{d}x$, $\mathrm{d}\mathcal{H}^{N-1}_y = t^{N-1} \mathrm{d}\mathcal{H}^{N-1}_x$, confirming $Q_{t\Omega, \beta}(v) = t^{-2} Q_{\Omega, t\beta}(u)$.
134. Euclidean check $F(\xi) = |\xi|$: $\mathcal{W}_R = \widetilde{\mathcal{W}}_R = B_R$, recovering the classical Robin ball bound.
135. Dirichlet limit $\beta \to \infty$: $-g'(R) = \beta g(R)$ forces $g(R) \to 0$ and $\mu_R \to \lambda_\infty(\widetilde{\mathcal{W}}_R)$.
136. Small-$\beta$ limit: $\mu_R = \frac{\beta N}{R} + O(\beta^2)$ matches $Q_\Omega(1) = \beta P_{\widetilde{F}}(\Omega)/|\Omega| \ge \beta N / R$.
137. Check line 76: $\widetilde{\mathcal{W}}_R = \{F^\circ(-x) < R\}$ has $\nu_{\widetilde{\mathcal{W}}_R}(x) = -\nabla F^\circ(-x) / |\nabla F^\circ(-x)|$.
138. Hence $-\nu_{\widetilde{\mathcal{W}}_R}(x) = \nabla F^\circ(-x) / |\nabla F^\circ(-x)|$, so line 12 gives $F(-\nu_{\widetilde{\mathcal{W}}_R}) = 1 / |\nabla F^\circ(-x)|$.
139. Integrating via coarea gives $P_{\widetilde{F}}(\widetilde{\mathcal{W}}_R) = N \kappa_F R^{N-1}$, verifying line 76.
140. Check line 109 Sard step: critical values of $u \in C^\infty(\overline{\Omega})$ have $1$-dimensional measure $0$.
141. At every regular value $t \in (0, M)$, $\{u = t\} \cap \Omega$ is a smooth hypersurface and $U_t$ has finite perimeter.
142. Check line 66 at $r \to 0$: $g(0) = 1$ gives $\int_0^r s^{N-1} g(s)\,\mathrm{d}s = \frac{r^N}{N}(1 + O(r))$.
143. Thus $\psi(r) = \frac{\mu_R}{N} r + O(r^2)$, confirming $\psi'(0^+) = \frac{\mu_R}{N} > 0$.
144. Check line 95 measurability: monotone $t \mapsto \psi(\rho(t))$ makes $\phi = \psi \circ \rho \circ u$ Borel and bounded in $[0, \beta]$.
145. Hence $\int_\Omega \phi^2 u^2 < \infty$ and Tonelli justifies lines 99-102 for nonnegative integrands.
146. Combining lines 128-131 concludes $\lambda_\beta(\Omega) \ge \lambda_\beta(\widetilde{\mathcal{W}}_R)$.
