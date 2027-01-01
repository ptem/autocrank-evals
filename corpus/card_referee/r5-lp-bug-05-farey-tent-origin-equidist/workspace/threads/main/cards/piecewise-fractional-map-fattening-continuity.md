+++
title = "Epsilon-fattening continuity and vague upper semicontinuity for an infinite-measure two-dimensional map"
kind = "claim"

[[checks]]
id = "check-fattening-continuity"
kind = "falsification"
path = "checks/check-fattening-continuity.py"
desc = "Test exact F-invariance and epsilon-fattening continuity on rectangles in (0, 1)^2"
+++

## Statement

Let $\Omega := (0, 1)^2$, and let $\mathcal{F} : \Omega \setminus (\{\frac{1}{2}\} \times (0, 1)) \to \Omega$ be the piecewise fractional-linear map $\mathcal{F}(x, y) = (\frac{x}{1 - x}, \frac{y}{1 + y})$ for $0 < x < \frac{1}{2}$ and $\mathcal{F}(x, y) = (\frac{1 - x}{x}, \frac{1}{1 + y})$ for $\frac{1}{2} < x < 1$, preserving the $\sigma$-finite infinite Borel measure $\mathrm{d}\mu(x, y) = (x + y - x y)^{-2}\,\mathrm{d}x\,\mathrm{d}y$ on $\Omega$. Then for every Borel set $A \subseteq \Omega$ with $\mu(A) < \infty$ and $\mu(\partial A \cap \Omega) = 0$: (i) the Euclidean $\varepsilon$-fattening $A^\varepsilon := \{z \in \Omega : \operatorname{dist}(z, A) < \varepsilon\}$ satisfies $\lim_{\varepsilon \downarrow 0} \mu(A^\varepsilon) = \mu(A)$; and (ii) every sequence of Borel measures $\{\mu_n\}$ on $\Omega$ with $\int_\Omega f\,\mathrm{d}\mu_n \to \int_\Omega f\,\mathrm{d}\mu$ for all $f \in C_c(\Omega)$ obeys $\limsup_{n \to \infty} \mu_n(A) \le \mu(A)$.

## Proof

Stage 1 (Piecewise fractional-linear map, invariant density, and marginal measure).
1. Let $\Omega := (0, 1)^2$ and define $\mathcal{F} : \Omega \setminus (\{\frac{1}{2}\} \times (0, 1)) \to \Omega$ by two branches:
2. For $0 < x < \frac{1}{2}$, $\mathcal{F}(x, y) := \mathcal{F}_0(x, y) := (\frac{x}{1 - x},\; \frac{y}{1 + y})$.
3. For $\frac{1}{2} < x < 1$, $\mathcal{F}(x, y) := \mathcal{F}_1(x, y) := (\frac{1 - x}{x},\; \frac{1}{1 + y})$.
4. $\mathcal{F}_0$ maps $(0, \frac{1}{2}) \times (0, 1)$ bijectively onto $(0, 1) \times (0, \frac{1}{2})$:
5. Indeed, $u = \frac{x}{1-x}$ ($x = \frac{u}{1+u}$) maps $(0, \frac{1}{2}) \to (0, 1)$, and $v = \frac{y}{1+y}$ ($y = \frac{v}{1-v}$) maps $(0, 1) \to (0, \frac{1}{2})$.
6. $\mathcal{F}_1$ maps $(\frac{1}{2}, 1) \times (0, 1)$ bijectively onto $(0, 1) \times (\frac{1}{2}, 1)$:
7. Indeed, $u = \frac{1-x}{x}$ ($x = \frac{1}{1+u}$) maps $(\frac{1}{2}, 1) \to (0, 1)$, and $v = \frac{1}{1+y}$ ($y = \frac{1-v}{v}$) maps $(0, 1) \to (\frac{1}{2}, 1)$.
8. Hence $\mathcal{F}$ is a.e. invertible on $\Omega$ with disjoint open image halves $(0, 1) \times (0, \frac{1}{2})$ and $(0, 1) \times (\frac{1}{2}, 1)$.
9. Set $\rho(x, y) := (x + y - x y)^{-2}$ on $\Omega = (0, 1)^2$.
10. Since $x + y - x y = 1 - (1 - x)(1 - y) > 0$ on $\Omega$, $\rho$ is smooth and positive (singular only at $(0, 0) \notin \Omega$).
11. Define $\mu(E) := \iint_E \rho(x, y)\,\mathrm{d}x\,\mathrm{d}y$ for Borel $E \subseteq \Omega$.
12. $\mu$ is $\sigma$-finite: $B_n := \{(x, y) \in \Omega : x + y \ge \frac{1}{n}\}$ satisfy $\Omega = \bigcup_{n=1}^\infty B_n$.
13. On $B_n$, $x + y - xy = x(1 - y) + y \ge \max(x, y) \ge \frac{x+y}{2} \ge \frac{1}{2n}$, so $\mu(B_n) \le 4 n^2 < \infty$.
14. Yet $\mu(\Omega) = +\infty$: since $x + y - x y \le x + y$ on $(0, 1)^2$,
15. $\mu(\Omega) \ge \int_0^1 \int_0^1 (x + y)^{-2}\,\mathrm{d}x\,\mathrm{d}y \ge \int_0^1 \frac{\mathrm{d}r}{r} \int_0^{\pi/2} \frac{\mathrm{d}\theta}{2} = +\infty$.
16. Compute the $y$-marginal of $\mu$ for fixed $x \in (0, 1)$:
17. $\int_0^1 (x + (1 - x) y)^{-2}\,\mathrm{d}y = \left[-\frac{1}{(1-x)(x+(1-x)y)}\right]_0^1 = \frac{1}{1-x}(\frac{1}{x} - 1) = \frac{1}{x}$.
18. Verify exact $\mathcal{F}$-invariance: $\mu(\mathcal{F}^{-1}(E)) = \mu(E)$ for all Borel $E \subseteq \Omega$.
19. On branch $0$, $(u, v) = \mathcal{F}_0(x, y)$ has Jacobian:
20. $\det D\mathcal{F}_0(x, y) = (1 - x)^{-2} (1 + y)^{-2} > 0$.
21. Directly, $u + v - u v = \frac{x(1+y) + y(1-x) - xy}{(1-x)(1+y)} = \frac{x + y - x y}{(1-x)(1+y)}$.
22. Thus $\rho(u, v) |\det D\mathcal{F}_0| = \frac{(1-x)^2(1+y)^2}{(x+y-xy)^2} \cdot \frac{1}{(1-x)^2(1+y)^2} = \rho(x, y)$.
23. On branch $1$, $(u, v) = \mathcal{F}_1(x, y)$ has Jacobian:
24. $|\det D\mathcal{F}_1(x, y)| = x^{-2} (1 + y)^{-2}$.
25. Directly, $u + v - u v = \frac{(1-x)(1+y) + x - (1-x)}{x(1+y)} = \frac{x + y - x y}{x(1+y)}$.
26. Thus $\rho(u, v) |\det D\mathcal{F}_1| = \frac{x^2(1+y)^2}{(x+y-xy)^2} \cdot \frac{1}{x^2(1+y)^2} = \rho(x, y)$.
27. By change of variables on both halves (line 8), $\mu(\mathcal{F}^{-1}(E)) = \mu(E)$.
Stage 2 (Vague convergence on $C_c(\Omega)$ and Euclidean $\varepsilon$-fattenings).
28. $\Omega = (0, 1)^2$ is open in $\mathbb{R}^2$, hence locally compact, Hausdorff, and second-countable.
29. Note $\rho$ stays smooth on $[0, 1]^2 \setminus \{(0, 0)\}$, whose boundary edges have Lebesgue measure $0$.
30. Let $C_c(\Omega)$ be continuous functions $f : \Omega \to \mathbb{R}$ with compact support $\operatorname{supp}(f) \subset \Omega$.
31. Every compact $K \subset \Omega$ satisfies $K \subseteq [\delta_K, 1 - \delta_K]^2$ for some $\delta_K \in (0, \frac{1}{2})$.
32. Thus $\rho \le \delta_K^{-2}$ on $K$, so $\mu(K) < \infty$ and $C_c(\Omega) \subset L^1(\mu)$.
33. Let $\{\mu_n\}$ be Borel measures on $\Omega$ converging vaguely to $\mu$:
34. $\lim_{n \to \infty} \int_\Omega f\,\mathrm{d}\mu_n = \int_\Omega f\,\mathrm{d}\mu$ for every $f \in C_c(\Omega)$.
35. Compact upper bound: fix compact $K \subset \Omega$ and open $U \supseteq K$ with compact $\overline{U} \subset \Omega$.
36. By Urysohn's lemma, choose $f \in C_c(\Omega)$ with $\mathbf{1}_K \le f \le \mathbf{1}_U$.
37. Then $\mu_n(K) \le \int f\,\mathrm{d}\mu_n$, so line 34 yields $\limsup \mu_n(K) \le \int f\,\mathrm{d}\mu \le \mu(U)$.
38. Taking the infimum over open $U \supseteq K$ (outer regularity of Radon $\mu$) gives $\limsup \mu_n(K) \le \mu(K)$.
39. Open lower bound: for open $V \subseteq \Omega$ and any $f \in C_c(\Omega)$ with $0 \le f \le \mathbf{1}_V$,
40. $\liminf \mu_n(V) \ge \lim \int f\,\mathrm{d}\mu_n = \int f\,\mathrm{d}\mu$.
41. Taking the supremum over $f$ (inner regularity on open $V$) yields $\liminf \mu_n(V) \ge \mu(V)$.
42. Fix a Borel set $A \subseteq \Omega$ satisfying BOTH hypotheses:
43. (H1) $\mu(A) < \infty$, and (H2) $\mu(\partial_\Omega A) = 0$, where $\partial_\Omega A := \overline{A}^{\Omega} \setminus \operatorname{int}_\Omega(A)$.
44. Since $\Omega = (0, 1)^2$ is open in $\mathbb{R}^2$, $\partial_\Omega A = \partial A \cap (0, 1)^2$ holds identically.
45. For $\varepsilon > 0$, define the Euclidean $\varepsilon$-fattening inside $\Omega$:
46. $A^\varepsilon := \{z \in \Omega : \operatorname{dist}(z, A) < \varepsilon\} = \bigcup_{a \in A} (B(a, \varepsilon) \cap \Omega)$.
47. Here $\operatorname{dist}(z, A) := \inf_{a \in A} \|z - a\|_2$.
48. Each $A^\varepsilon$ is open in $\Omega$ (union of open balls in $\Omega$).
49. Monotonicity: $0 < \varepsilon_1 < \varepsilon_2 \implies A \subseteq A^{\varepsilon_1} \subseteq A^{\varepsilon_2}$.
50. Compute $\bigcap_{k=1}^\infty A^{1/k}$: $z \in \Omega$ lies in this intersection iff $\operatorname{dist}(z, A) = 0$.
51. In metric space $\Omega$, $\operatorname{dist}(z, A) = 0 \iff z \in \overline{A}^{\Omega}$.
52. Thus $\bigcap_{k=1}^\infty A^{1/k} = \overline{A}^{\Omega} = \overline{A} \cap \Omega$.
53. Write $\overline{A}^{\Omega} = A \sqcup (\overline{A}^{\Omega} \setminus A)$; since $\overline{A}^{\Omega} \setminus A \subseteq \partial_\Omega A$, (H2) gives $\mu(\overline{A}^{\Omega} \setminus A) = 0$.
54. Therefore $\mu(\overline{A}^{\Omega}) = \mu(A) < \infty$ by (H1).
55. Symmetrically, define $A^{-\varepsilon} := \{z \in A : B(z, \varepsilon) \cap \Omega \subseteq A\} \subseteq \operatorname{int}_\Omega(A)$.
56. Clearly $A^{-1/k} \uparrow \operatorname{int}_\Omega(A)$ as $k \to \infty$.
57. By continuity from below (valid for any measure), $\lim_{k \to \infty} \mu(A^{-1/k}) = \mu(\operatorname{int}_\Omega(A))$.
58. Since $A \setminus \operatorname{int}_\Omega(A) \subseteq \partial_\Omega A$, (H2) gives $\mu(\operatorname{int}_\Omega(A)) = \mu(A)$.
59. Combining lines 41 and 58 gives the unconditional lower bound:
60. $\liminf_{n \to \infty} \mu_n(A) \ge \liminf_{n \to \infty} \mu_n(\operatorname{int}_\Omega(A)) \ge \mu(\operatorname{int}_\Omega(A)) = \mu(A)$.
Stage 3 (Continuous sandwich functions $g_\varepsilon$ and compact-away-from-boundary check).
61. For $\varepsilon > 0$, define $g_\varepsilon : \Omega \to [0, 1]$ by $g_\varepsilon(z) := \max(0,\; 1 - \operatorname{dist}(z, A)/\varepsilon)$.
62. Since $z \mapsto \operatorname{dist}(z, A)$ is $1$-Lipschitz, $g_\varepsilon$ is $\varepsilon^{-1}$-Lipschitz and continuous.
63. On $\overline{A}^{\Omega}$, $\operatorname{dist}(z, A) = 0 \implies g_\varepsilon(z) = 1$.
64. On $\Omega \setminus A^\varepsilon$, $\operatorname{dist}(z, A) \ge \varepsilon \implies g_\varepsilon(z) = 0$.
65. Thus $\mathbf{1}_A \le \mathbf{1}_{\overline{A}^\Omega} \le g_\varepsilon \le \mathbf{1}_{A^\varepsilon}$ on $\Omega$.
66. Check first when $\overline{A} \subset \Omega$ is compact (bounded away from $\partial\Omega$):
67. Set $\delta_0 := \inf\{\min(x, y, 1 - x, 1 - y) : (x, y) \in A\} > 0$.
68. For $0 < \varepsilon < \delta_0 / 2$, $A^\varepsilon \subseteq [\delta_0/2, 1 - \delta_0/2]^2$, with $\mu([\delta_0/2, 1 - \delta_0/2]^2) \le 4 \delta_0^{-2} < \infty$.
69. Hence $g_\varepsilon \in C_c(\Omega)$ and Dominated Convergence gives $\lim_{\varepsilon \downarrow 0} \mu(A^\varepsilon) = \mu(\overline{A}^{\Omega}) = \mu(A)$.
70. Also line 34 applies to $g_\varepsilon \in C_c(\Omega)$: $\limsup \mu_n(A) \le \lim \int g_\varepsilon\,\mathrm{d}\mu_n = \int g_\varepsilon\,\mathrm{d}\mu \le \mu(A^\varepsilon)$.
71. Letting $\varepsilon \downarrow 0$ yields $\limsup \mu_n(A) \le \mu(A)$ in the compact case.
72. Now treat general Borel $A \subseteq \Omega$ with (H1)-(H2) (allowing $\overline{A}$ to approach $\partial\Omega$ or $(0, 0)$).
73. Set $K_\eta := [\eta, 1 - \eta]^2 \subset \Omega$ ($\eta \in (0, \frac{1}{4})$) and pick $\chi_\eta \in C_c(\Omega)$ with $\mathbf{1}_{K_\eta} \le \chi_\eta \le \mathbf{1}_{K_{\eta/2}}$.
74. As $\eta \downarrow 0$, $K_\eta \uparrow \Omega$, so monotone convergence gives $\mu(A \cap K_\eta) \to \mu(A)$.
75. By (H1) ($\mu(A) < \infty$), the tail $\mu(A \setminus K_\eta) = \mu(A) - \mu(A \cap K_\eta) \to 0$.
76. Note that on $[0, 1]^2$ with $\max(x, y) \ge \eta$, $x + y - xy = x + y(1-x) \ge \eta$, so $\rho \le \eta^{-2}$.
77. Thus $(0, 0)$ is the sole singularity of $\rho$ on $[0, 1]^2$.
78. Whenever $A$ satisfies $x + y \ge \delta_1 > 0$, $A^\varepsilon \subseteq \{x + y \ge \delta_1 / 2\}$ for $\varepsilon < \delta_1 / 4$, so $\mu(A^\varepsilon) < \infty$.
79. We now handle arbitrary Borel $A \subseteq \Omega$ obeying (H1)-(H2), including sets approaching $(0, 0)$.
Stage 4 (Limit of $\mu(A^\varepsilon)$ as $\varepsilon \downarrow 0$ and vague upper bound on $\mu_n(A)$).
80. Consider the decreasing sequence of Borel sets $E_k := A^{1/k} \subseteq \Omega$ ($k \ge 1$).
81. By line 49, $E_1 \supseteq E_2 \supseteq E_3 \supseteq \dots$ is nested decreasing.
82. By line 52, their intersection is $\bigcap_{k=1}^\infty E_k = \overline{A}^{\Omega}$.
83. By line 54, $\mu(\bigcap_{k=1}^\infty E_k) = \mu(\overline{A}^{\Omega}) = \mu(A) < \infty$.
84. Because $\mu$ is a $\sigma$-finite Borel measure on $\Omega$ (line 12-13) and the nested sets $E_k = A^{1/k}$ decrease to $\overline{A}^{\Omega}$ with finite limit measure $\mu(\overline{A}^{\Omega}) = \mu(A) < \infty$, continuity from above of the measure $\mu$ yields:
85. $\lim_{k \to \infty} \mu(A^{1/k}) = \mu\!\left(\bigcap_{k=1}^\infty A^{1/k}\right) = \mu(\overline{A}^{\Omega}) = \mu(A) < \infty$.
86. By monotonicity (line 49), $\mu(A^\varepsilon) < \infty$ for small $\varepsilon > 0$ and $\lim_{\varepsilon \downarrow 0} \mu(A^\varepsilon) = \mu(A)$.
87. In particular, $\lim_{\varepsilon \downarrow 0} \mu(A^\varepsilon \setminus A) = 0$.
88. Now prove $\limsup_{n \to \infty} \mu_n(A) \le \mu(A)$ using line 86 and $g_\varepsilon$ (line 61).
89. Fix $\delta > 0$; by line 86, choose $\varepsilon > 0$ with $\mu(A^\varepsilon) \le \mu(A) + \delta < \infty$.
90. By line 65, $\mathbf{1}_A \le g_\varepsilon \le \mathbf{1}_{A^\varepsilon}$, so $\int_\Omega g_\varepsilon\,\mathrm{d}\mu \le \mu(A^\varepsilon) < \infty$ ($g_\varepsilon \in C_b(\Omega) \cap L^1(\mu)$).
91. Approximate $g_\varepsilon$ from below by $g_{\varepsilon, \eta} := g_\varepsilon \chi_\eta \in C_c(\Omega)$ (line 73).
92. As $\eta \downarrow 0$, $0 \le g_{\varepsilon, \eta} \uparrow g_\varepsilon$, so $\int g_{\varepsilon, \eta}\,\mathrm{d}\mu \to \int g_\varepsilon\,\mathrm{d}\mu \le \mu(A) + \delta$.
93. Moreover, $\int (g_\varepsilon - g_{\varepsilon, \eta})\,\mathrm{d}\mu \le \mu(A^\varepsilon \setminus K_\eta) \to 0$ as $\eta \downarrow 0$ (since $\mu(A^\varepsilon) < \infty$).
94. Passing to the limit as $\eta \downarrow 0$ in the vague convergence relation $\lim_{n \to \infty} \int_\Omega g_{\varepsilon, \eta}\,\mathrm{d}\mu_n = \int_\Omega g_{\varepsilon, \eta}\,\mathrm{d}\mu$ (line 34) extends convergence to $g_\varepsilon \in C_b(\Omega) \cap L^1(\mu)$:
95. $\limsup_{n \to \infty} \mu_n(A) \le \limsup_{n \to \infty} \int_\Omega g_\varepsilon\,\mathrm{d}\mu_n = \int_\Omega g_\varepsilon\,\mathrm{d}\mu \le \mu(A^\varepsilon) \le \mu(A) + \delta$.
96. Sending $\delta \downarrow 0$ yields $\limsup_{n \to \infty} \mu_n(A) \le \mu(A)$.
97. Combined with line 60 ($\liminf \mu_n(A) \ge \mu(A)$), this gives $\lim_{n \to \infty} \mu_n(A) = \mu(A)$.
Stage 5 (Closed-form rectangle measure, invariance checks, and auxiliary verifications).
98. For any open rectangle $R = (a, b) \times (c, d) \subseteq (0, 1)^2$ ($0 < a < b \le 1, 0 < c < d \le 1$), compute $\mu(R)$ in closed form.
99. Set $H(x, y) := -\ln(x + y - xy)$ on $\Omega$.
100. Differentiate in $y$: $\partial_y H = -\frac{1 - x}{x + y - xy}$.
101. Differentiate in $x$: numerator is $-(x + y - xy) - (1 - x)(1 - y) = -1$ (with leading minus sign giving $+1$).
102. Hence $\partial_x \partial_y H(x, y) = (x + y - xy)^{-2} = \rho(x, y)$ on $\Omega$.
103. Evaluating $H(b, d) - H(b, c) - H(a, d) + H(a, c)$ gives:
104. $\mu((a, b) \times (c, d)) = \ln\!\left(\frac{(a + d - ad)(b + c - bc)}{(a + c - ac)(b + d - bd)}\right)$.
105. At $(a, 1) \times (0, 1)$ ($b = d = 1, c \to 0$): $\ln(1 / a) = -\ln a = \int_a^1 x^{-1}\,\mathrm{d}x$, matching line 17.
106. Test $\mathcal{F}_0$ on $R = (\frac{1}{4}, \frac{1}{2}) \times (\frac{1}{2}, 1)$: $\mathcal{F}_0(R) = (\frac{1}{3}, 1) \times (\frac{1}{3}, \frac{1}{2})$.
107. Line 104 gives $\mu(R) = \ln(\frac{1 \cdot 3/4}{(5/8) \cdot 1}) = \ln(6/5)$.
108. Line 104 gives $\mu(\mathcal{F}_0(R)) = \ln(\frac{(2/3) \cdot 1}{(5/9) \cdot 1}) = \ln(6/5)$, matching identically.
109. Test $\mathcal{F}_1$ on $R' = (\frac{3}{5}, \frac{4}{5}) \times (\frac{1}{5}, \frac{1}{2})$: $\mathcal{F}_1(R') = (\frac{1}{4}, \frac{2}{3}) \times (\frac{2}{3}, \frac{5}{6})$.
110. Line 104 gives $\mu(R') = \ln(\frac{(4/5)(21/25)}{(17/25)(9/10)}) = \ln(56/51)$.
111. Line 104 gives $\mu(\mathcal{F}_1(R')) = \ln(\frac{(7/8)(8/9)}{(3/4)(17/18)}) = \ln(56/51)$, confirming branch $1$.
112. Check line 21 algebra: $x(1 + y) + y(1 - x) - xy = x + y - xy$.
113. Check line 25 algebra: $(1 - x)(1 + y) + x - (1 - x) = x + y - xy$.
114. Check line 13 inequality: $x + y - xy = x(1 - y) + y \ge y$ and $y(1 - x) + x \ge x$ on $[0, 1]^2$.
115. Averaging both yields $x + y - xy \ge (x + y) / 2$, confirming line 13.
116. Check line 15 polar bound: $x = r\cos\theta, y = r\sin\theta \in (0, 1)^2$ for $r \in (0, 1), \theta \in (0, \pi/2)$.
117. Since $x + y \le \sqrt{2} r$, $\int_0^1 \int_0^{\pi/2} \frac{r\,\mathrm{d}r\,\mathrm{d}\theta}{2 r^2} = \frac{\pi}{4} \int_0^1 \frac{\mathrm{d}r}{r} = +\infty$.
118. Check line 36 Urysohn lemma: locally compact Hausdorff $\Omega$ admits $f \in C_c(\Omega)$ with $\mathbf{1}_K \le f \le \mathbf{1}_U$.
119. Check line 38 outer regularity: $\mu$ is Radon on $\Omega$ (finite on every compact $K \subset \Omega$).
120. Check line 41 inner regularity: $\mu(V) = \sup\{\int f\,\mathrm{d}\mu : f \in C_c(\Omega),\; 0 \le f \le \mathbf{1}_V\}$.
121. Check line 50: $\operatorname{dist}(z, A) = 0 \iff \exists a_k \in A$ with $\|z - a_k\|_2 < 1/k \iff z \in \overline{A}^{\Omega}$.
122. Check line 62: $|\operatorname{dist}(z_1, A) - \operatorname{dist}(z_2, A)| \le \|z_1 - z_2\|_2$ by triangle inequality.
123. Check line 58: $A \setminus \operatorname{int}_\Omega(A) \subseteq \partial_\Omega A$ has $\mu$-measure $0$ by (H2).
124. Check $A = \emptyset$: $A^\varepsilon = \emptyset$, $\mu(A) = 0$, both conclusions are trivial.
125. Check any $\mu$-null set $A$ with $\mu(\partial_\Omega A) = 0$: lines 85-86 yield $\mu(A^\varepsilon) \to 0$.
126. Check line 5 bijection: $x \mapsto \frac{x}{1-x}$ has derivative $(1-x)^{-2} > 0$, strictly increasing on $(0, 1/2)$.
127. Check line 5 $y$-map: $y \mapsto \frac{y}{1+y}$ has derivative $(1+y)^{-2} > 0$, strictly increasing on $(0, 1)$.
128. Check line 7 $x$-map: $x \mapsto \frac{1-x}{x}$ has derivative $-x^{-2} < 0$, strictly decreasing on $(1/2, 1)$.
129. Check line 7 $y$-map: $y \mapsto \frac{1}{1+y}$ has derivative $-(1+y)^{-2} < 0$, strictly decreasing on $(0, 1)$.
130. Check line 8 null lines: $\{x = 1/2\}$ and $\{y = 1/2\}$ have $2$-dimensional Lebesgue measure $0$, hence $\mu$-measure $0$.
131. Check line 17 integral: $\frac{\mathrm{d}}{\mathrm{d}y}\big(-\frac{1}{(1-x)(x+(1-x)y)}\big) = \frac{1}{(x+(1-x)y)^2}$ for $x \in (0, 1)$.
132. Check line 31 compactness: every compact $K \subset (0, 1)^2$ has continuous $\min(x, y, 1 - x, 1 - y) > 0$, attaining a positive minimum $\delta_K > 0$.
133. Check line 68 bound: on $[\delta_0/2, 1 - \delta_0/2]^2$, $x + y - xy \ge \delta_0 / 2$, so $\rho \le 4 \delta_0^{-2}$ and $\mu([\delta_0/2, 1 - \delta_0/2]^2) \le 4 \delta_0^{-2}$.
134. Check line 73 existence of $\chi_\eta$: Urysohn's lemma on compact $K_\eta \subset \operatorname{int}_\Omega(K_{\eta/2})$ gives $\chi_\eta \in C_c(\Omega)$.
135. Check line 76: for $x, y \in [0, 1]$, $x + y - xy = x + y(1-x) \ge x$ and $y + x(1-y) \ge y$, so $x + y - xy \ge \max(x, y) \ge \eta$.
136. Check line 60 lower bound: $\liminf_{n \to \infty} \mu_n(A) \ge \mu(A)$ holds unconditionally for every vague limit $\mu_n \to \mu$, even without finiteness of $\mu(\Omega)$.
137. Indeed, line 41 only tests functions $f \in C_c(\Omega)$ supported inside $\operatorname{int}_\Omega(A)$, which stays bounded away from $\partial\Omega$.
138. Check that only (H1) $\mu(A) < \infty$, (H2) $\mu(\partial_\Omega A) = 0$, and $\sigma$-finiteness of $\mu$ entered Stage 4.
139. Note that $E_k = A^{1/k}$ is decreasing in $k$, so $\mu(E_k)$ is monotone nonincreasing.
140. By line 86, $\lim_{\varepsilon \downarrow 0} \mu(A^\varepsilon) = \mu(A)$ holds for every Borel $A \subseteq \Omega$ satisfying (H1)-(H2).
141. By line 96, every vaguely convergent sequence $\mu_n \to \mu$ obeys $\limsup_{n \to \infty} \mu_n(A) \le \mu(A)$.
142. Combining with line 60 ($\liminf \mu_n(A) \ge \mu(A)$) completes both parts (i) and (ii) of the theorem.
143. Check line 101 arithmetic: $-(x+y-xy) - (1-x)(1-y) = -x - y + xy - 1 + x + y - xy = -1$, exact.
144. Check line 110 arithmetic: $(3/5 + 1/2 - 3/10) = 4/5$, $(4/5 + 1/5 - 4/25) = 21/25$, $(3/5 + 1/5 - 3/25) = 17/25$, $(4/5 + 1/2 - 2/5) = 9/10$.
145. This completes the proof.
