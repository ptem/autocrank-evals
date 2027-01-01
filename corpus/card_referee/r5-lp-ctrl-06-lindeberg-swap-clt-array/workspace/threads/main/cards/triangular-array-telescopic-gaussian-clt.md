+++
title = "Central limit theorem for row-wise independent triangular arrays via telescopic smooth replacement"
kind = "claim"

[[checks]]
id = "check-triangular-array-clt"
kind = "sanity"
path = "checks/check-triangular-array-clt.py"
desc = "Verify C_b^3 ramp polynomial and all three derivatives, E[|Z|^3] = sqrt(8/pi), tail decay, and exact discrete-convolution CDF convergence on an asymmetric non-i.i.d. array with zero-variance terms"
+++

## Statement

Let $\{X_{n, k} : 1 \le k \le m_n,\; n \ge 1\}$ be a triangular array of row-wise independent real random variables with $\mathbb{E}[X_{n, k}] = 0$, $\sigma_{n, k}^2 := \mathbb{E}[X_{n, k}^2] < \infty$, and $\sum_{k=1}^{m_n} \sigma_{n, k}^2 = 1$ for every $n \ge 1$. Assume that for every $\varepsilon > 0$, $\lim_{n \to \infty} \sum_{k=1}^{m_n} \mathbb{E}[X_{n, k}^2 \mathbf{1}_{\{|X_{n, k}| > \varepsilon\}}] = 0$. Then $S_n := \sum_{k=1}^{m_n} X_{n, k}$ converges in distribution to $Z \sim \mathcal{N}(0, 1)$, i.e. $\lim_{n \to \infty} \mathbb{P}(S_n \le t) = \Phi(t) := \frac{1}{\sqrt{2\pi}} \int_{-\infty}^t e^{-u^2/2}\,\mathrm{d}u$ for every $t \in \mathbb{R}$.

## Proof

Stage 1 (Vanishing maximum variance and independent Gaussian comparison row).
1. Let $\{X_{n, k} : 1 \le k \le m_n\}$ be a row-wise independent triangular array of real random variables.
2. Assume $\mathbb{E}[X_{n, k}] = 0$, $\sigma_{n, k}^2 := \mathbb{E}[X_{n, k}^2] < \infty$, and $\sum_{k=1}^{m_n} \sigma_{n, k}^2 = 1$ for every $n \ge 1$.
3. Assume for every $\varepsilon > 0$ that $L_n(\varepsilon) := \sum_{k=1}^{m_n} \mathbb{E}[X_{n, k}^2 \mathbf{1}_{\{|X_{n, k}| > \varepsilon\}}] \to 0$ as $n \to \infty$.
4. Set $S_n := \sum_{k=1}^{m_n} X_{n, k}$ and $\Phi(t) := (2\pi)^{-1/2} \int_{-\infty}^t e^{-u^2/2}\,\mathrm{d}u$.
5. Prove $\delta_n := \max_{1 \le k \le m_n} \sigma_{n, k} \to 0$:
6. Fix $\varepsilon > 0$ and $1 \le k \le m_n$; split $X_{n, k}^2$ on $\{|X_{n, k}| \le \varepsilon\}$ and $\{|X_{n, k}| > \varepsilon\}$:
7. $\sigma_{n, k}^2 = \mathbb{E}[X_{n, k}^2 \mathbf{1}_{\{|X_{n, k}| \le \varepsilon\}}] + \mathbb{E}[X_{n, k}^2 \mathbf{1}_{\{|X_{n, k}| > \varepsilon\}}] \le \varepsilon^2 + L_n(\varepsilon)$.
8. Taking $\max_k$ gives $\delta_n^2 \le \varepsilon^2 + L_n(\varepsilon)$.
9. Taking $\limsup_{n \to \infty}$ with $L_n(\varepsilon) \to 0$ gives $\limsup \delta_n^2 \le \varepsilon^2$.
10. Sending $\varepsilon \downarrow 0$ yields $\lim_{n \to \infty} \delta_n = 0$.
11. Construct an independent Gaussian comparison row $\{Y_{n, 1}, \dots, Y_{n, m_n}\}$ for each $n$:
12. Pass to the product space $(\Omega_n \times \mathbb{R}^{m_n}, \mathbb{P}_n \otimes \gamma_n)$ (preserving the law of $S_n$), carrying i.i.d. $Z_1, \dots, Z_{m_n} \sim \mathcal{N}(0, 1)$ independent of $(X_{n, 1}, \dots, X_{n, m_n})$.
13. Set $Y_{n, k} := \sigma_{n, k} Z_k \sim \mathcal{N}(0, \sigma_{n, k}^2)$ (with $Y_{n, k} \equiv 0$ when $\sigma_{n, k} = 0$, matching $X_{n, k} = 0$ a.s.).
14. Then $\{X_{n, 1}, \dots, X_{n, m_n}, Y_{n, 1}, \dots, Y_{n, m_n}\}$ are jointly independent.
15. Check moments: $\mathbb{E}[Y_{n, k}] = 0 = \mathbb{E}[X_{n, k}]$ and $\mathbb{E}[Y_{n, k}^2] = \sigma_{n, k}^2 = \mathbb{E}[X_{n, k}^2]$.
16. Compute $\mathbb{E}[|Y_{n, k}|^3] = \sigma_{n, k}^3 \mathbb{E}[|Z_1|^3]$:
17. $\mathbb{E}[|Z_1|^3] = \frac{2}{\sqrt{2\pi}} \int_0^\infty u^3 e^{-u^2/2}\,\mathrm{d}u = \frac{2}{\sqrt{2\pi}} \int_0^\infty 2 v e^{-v}\,\mathrm{d}v = \frac{4}{\sqrt{2\pi}}$ ($v = u^2/2$).
18. Since $\sqrt{8 / \pi} < 2$ ($8 < 4 \pi$), we have $\mathbb{E}[|Y_{n, k}|^3] \le 2 \sigma_{n, k}^3$.
19. Set $T_n := \sum_{k=1}^{m_n} Y_{n, k}$; its characteristic function is $\prod_{k=1}^{m_n} e^{-\frac{1}{2} \sigma_{n, k}^2 t^2} = e^{-t^2/2}$.
20. Hence $T_n \sim \mathcal{N}(0, 1)$ for every $n \ge 1$.
Stage 2 (Two-regime Taylor remainder bound for $h \in C_b^3(\mathbb{R})$ and telescopic swap).
21. Let $h \in C_b^3(\mathbb{R})$ with finite $M_r := \sup_{x \in \mathbb{R}} |h^{(r)}(x)| < \infty$ ($r = 0, 1, 2, 3$).
22. Define $R_h(w, x) := h(w + x) - h(w) - h'(w) x - \frac{1}{2} h''(w) x^2$.
23. Prove two pointwise bounds on $|R_h(w, x)|$:
24. Cubic bound: by 3rd-order Taylor's theorem, $R_h(w, x) = \frac{1}{6} h'''(\xi_1) x^3$ for some $\xi_1$ between $w$ and $w + x$.
25. Thus $|R_h(w, x)| \le \frac{M_3}{6} |x|^3$ for all $w, x \in \mathbb{R}$.
26. Quadratic bound: by 2nd-order Taylor's theorem, $h(w + x) - h(w) - h'(w) x = \frac{1}{2} h''(\xi_2) x^2$.
27. Subtracting $\frac{1}{2} h''(w) x^2$ gives $R_h(w, x) = \frac{1}{2} (h''(\xi_2) - h''(w)) x^2$.
28. Since $|h''(\xi_2) - h''(w)| \le 2 M_2$, we obtain $|R_h(w, x)| \le M_2 x^2$.
29. Combining lines 25 and 28 yields $|R_h(w, x)| \le \min(\frac{M_3}{6} |x|^3,\; M_2 x^2)$.
30. For fixed $n \ge 1$ and $0 \le k \le m_n$, define the hybrid sums:
31. $U_{n, k} := \sum_{j=1}^k X_{n, j} + \sum_{j=k+1}^{m_n} Y_{n, j}$ ($U_{n, 0} = T_n$, $U_{n, m_n} = S_n$).
32. For $1 \le k \le m_n$, set $W_{n, k} := \sum_{j=1}^{k-1} X_{n, j} + \sum_{j=k+1}^{m_n} Y_{n, j}$.
33. Then $U_{n, k} = W_{n, k} + X_{n, k}$ and $U_{n, k-1} = W_{n, k} + Y_{n, k}$.
34. Telescoping over $k = 1, \dots, m_n$ gives:
35. $h(S_n) - h(T_n) = \sum_{k=1}^{m_n} (h(W_{n, k} + X_{n, k}) - h(W_{n, k} + Y_{n, k}))$.
36. By line 14, $W_{n, k}$ depends only on $\{X_{n, j} : j < k\} \cup \{Y_{n, j} : j > k\}$.
37. Thus $W_{n, k}$ is independent of $X_{n, k}$ AND independent of $Y_{n, k}$.
38. Expanding each summand via line 22 yields:
39. $h(W_{n, k} + X_{n, k}) - h(W_{n, k} + Y_{n, k}) = h'(W_{n, k})(X_{n, k} - Y_{n, k}) + \frac{1}{2} h''(W_{n, k})(X_{n, k}^2 - Y_{n, k}^2) + R_h(W_{n, k}, X_{n, k}) - R_h(W_{n, k}, Y_{n, k})$.
Stage 3 (Moment cancellation and $\mathbb{E}[h(S_n)] \to \mathbb{E}[h(Z)]$ for $h \in C_b^3(\mathbb{R})$).
40. Integrability: $|h'(W_{n, k})| \le M_1$, $|h''(W_{n, k})| \le M_2$, and $X_{n, k}, Y_{n, k} \in L^2 \subseteq L^1$.
41. Also $|R_h(W_{n, k}, X_{n, k})| \le M_2 X_{n, k}^2 \in L^1$ and $|R_h(W_{n, k}, Y_{n, k})| \le M_2 Y_{n, k}^2 \in L^1$.
42. By independence (line 37) and matching moments (line 15):
43. $\mathbb{E}[h'(W_{n, k}) X_{n, k}] = \mathbb{E}[h'(W_{n, k})] \mathbb{E}[X_{n, k}] = 0 = \mathbb{E}[h'(W_{n, k}) Y_{n, k}]$.
44. $\mathbb{E}[h''(W_{n, k}) X_{n, k}^2] = \mathbb{E}[h''(W_{n, k})] \sigma_{n, k}^2 = \mathbb{E}[h''(W_{n, k}) Y_{n, k}^2]$.
45. Hence taking expectations in line 39 cancels both Taylor terms identically:
46. $\mathbb{E}[h(W_{n, k} + X_{n, k}) - h(W_{n, k} + Y_{n, k})] = \mathbb{E}[R_h(W_{n, k}, X_{n, k})] - \mathbb{E}[R_h(W_{n, k}, Y_{n, k})]$.
47. Fix $\varepsilon > 0$ and split $\mathbb{E}[|R_h(W_{n, k}, X_{n, k})|]$ at $|X_{n, k}| = \varepsilon$:
48. On $\{|X_{n, k}| \le \varepsilon\}$, line 25 gives $|R_h(W_{n, k}, X_{n, k})| \le \frac{M_3}{6} |X_{n, k}|^3 \le \frac{M_3}{6} \varepsilon X_{n, k}^2$.
49. On $\{|X_{n, k}| > \varepsilon\}$, line 28 gives $|R_h(W_{n, k}, X_{n, k})| \le M_2 X_{n, k}^2$.
50. Taking expectations yields:
51. $\mathbb{E}[|R_h(W_{n, k}, X_{n, k})|] \le \frac{M_3}{6} \varepsilon \sigma_{n, k}^2 + M_2 \mathbb{E}[X_{n, k}^2 \mathbf{1}_{\{|X_{n, k}| > \varepsilon\}}]$.
52. For $Y_{n, k}$, lines 18 and 25 give:
53. $\mathbb{E}[|R_h(W_{n, k}, Y_{n, k})|] \le \frac{M_3}{6} \mathbb{E}[|Y_{n, k}|^3] \le \frac{M_3}{3} \sigma_{n, k}^3 \le \frac{M_3}{3} \delta_n \sigma_{n, k}^2$.
54. Summing line 46 over $k = 1, \dots, m_n$ with $\sum \sigma_{n, k}^2 = 1$ (line 2):
55. $|\mathbb{E}[h(S_n)] - \mathbb{E}[h(Z)]| \le \sum_{k=1}^{m_n} (\mathbb{E}[|R_h(W_{n, k}, X_{n, k})|] + \mathbb{E}[|R_h(W_{n, k}, Y_{n, k})|])$.
56. Substituting lines 51 and 53 gives for every $\varepsilon > 0$:
57. $|\mathbb{E}[h(S_n)] - \mathbb{E}[h(Z)]| \le \frac{M_3}{6} \varepsilon + M_2 L_n(\varepsilon) + \frac{M_3}{3} \delta_n$.
58. Taking $\limsup_{n \to \infty}$ with $L_n(\varepsilon) \to 0$ (line 3) and $\delta_n \to 0$ (line 10):
59. $\limsup_{n \to \infty} |\mathbb{E}[h(S_n)] - \mathbb{E}[h(Z)]| \le \frac{M_3}{6} \varepsilon$.
60. Sending $\varepsilon \downarrow 0$ proves:
61. $\lim_{n \to \infty} \mathbb{E}[h(S_n)] = \mathbb{E}[h(Z)]$ for every $h \in C_b^3(\mathbb{R})$!
Stage 4 (Explicit $C_b^3$ polynomial step mollifiers and CDF convergence $\mathbb{P}(S_n \le t) \to \Phi(t)$).
62. Build a ramp $\psi \in C_b^3(\mathbb{R})$ with $\psi = 1$ on $(-\infty, 0]$, $\psi = 0$ on $[1, \infty)$, $0 \le \psi \le 1$.
63. Compute $I_3 := \int_0^1 s^3 (1 - s)^3\,\mathrm{d}s$ via $(1 - s)^3 = 1 - 3 s + 3 s^2 - s^3$:
64. $I_3 = \frac{1}{4} - \frac{3}{5} + \frac{3}{6} - \frac{1}{7} = \frac{105 - 252 + 210 - 60}{420} = \frac{1}{140}$.
65. Set $\psi(u) := 1$ ($u \le 0$), $\psi(u) := 0$ ($u \ge 1$), and on $(0, 1)$:
66. $\psi(u) := 1 - 140 \int_0^u s^3 (1 - s)^3\,\mathrm{d}s = 1 - 35 u^4 + 84 u^5 - 70 u^6 + 20 u^7$.
67. Check endpoints: $\psi(0) = 1$, $\psi(1) = 1 - 35 + 84 - 70 + 20 = 0$.
68. Check monotonicity: $\psi'(u) = -140 u^3 (1 - u)^3 \le 0$ on $[0, 1]$, so $0 \le \psi(u) \le 1$.
69. Compute derivatives $1..3$ on $(0, 1)$:
70. $\psi'(u) = -140 u^3 (1 - u)^3$, vanishing at $u = 0, 1$.
71. $\psi''(u) = -420 u^2 (1 - u)^2 (1 - 2 u)$, vanishing at $u = 0, 1$.
72. Differentiating $(u - u^2)^2 (1 - 2 u)$ gives $2 u (1 - u)(1 - 5 u + 5 u^2)$.
73. Thus $\psi'''(u) = -840 u (1 - u)(1 - 5 u + 5 u^2)$, vanishing at $u = 0, 1$.
74. Matching $(1, 0, 0, 0)$ at $u = 0$ and $(0, 0, 0, 0)$ at $u = 1$ puts $\psi \in C_b^3(\mathbb{R})$!
75. Fix $t \in \mathbb{R}$ and $\delta > 0$, and define lower/upper mollifiers:
76. $h_{t, \delta}^-(x) := \psi((x - t + \delta)/\delta)$ and $h_{t, \delta}^+(x) := \psi((x - t)/\delta)$.
77. Clearly $h_{t, \delta}^-, h_{t, \delta}^+ \in C_b^3(\mathbb{R})$ (derivatives scale by $\delta^{-r} < \infty$).
78. Verify the pointwise sandwich:
79. $\mathbf{1}_{(-\infty, t - \delta]}(x) \le h_{t, \delta}^-(x) \le \mathbf{1}_{(-\infty, t]}(x) \le h_{t, \delta}^+(x) \le \mathbf{1}_{(-\infty, t + \delta]}(x)$.
80. For $h_{t, \delta}^-$: $1$ on $(-\infty, t - \delta]$, $0$ on $[t, \infty)$, and in $[0, 1]$ on $(t - \delta, t)$.
81. For $h_{t, \delta}^+$: $1$ on $(-\infty, t]$, $0$ on $[t + \delta, \infty)$, and in $[0, 1]$ on $(t, t + \delta)$.
82. Taking expectations gives $\mathbb{E}[h_{t, \delta}^-(S_n)] \le \mathbb{P}(S_n \le t) \le \mathbb{E}[h_{t, \delta}^+(S_n)]$.
83. Sending $n \to \infty$ via line 61 yields:
84. $\mathbb{E}[h_{t, \delta}^-(Z)] \le \liminf \mathbb{P}(S_n \le t) \le \limsup \mathbb{P}(S_n \le t) \le \mathbb{E}[h_{t, \delta}^+(Z)]$.
85. By the outer inequalities of line 79 applied to $Z \sim \mathcal{N}(0, 1)$:
86. $\Phi(t - \delta) \le \mathbb{E}[h_{t, \delta}^-(Z)]$ and $\mathbb{E}[h_{t, \delta}^+(Z)] \le \Phi(t + \delta)$.
87. Substituting into line 84 gives for every $\delta > 0$:
88. $\Phi(t - \delta) \le \liminf \mathbb{P}(S_n \le t) \le \limsup \mathbb{P}(S_n \le t) \le \Phi(t + \delta)$.
89. Since $\Phi$ is continuous ($|\Phi(t + \delta) - \Phi(t)| \le (2\pi)^{-1/2} \delta$),
90. sending $\delta \downarrow 0$ yields $\lim_{n \to \infty} \mathbb{P}(S_n \le t) = \Phi(t)$ for all $t \in \mathbb{R}$!
Stage 5 (Checking derivatives of $\psi$, degenerate terms, i.i.d./non-i.i.d. regimes, and details).
91. Verify line 66 expansion: $140(\frac{u^4}{4} - \frac{3 u^5}{5} + \frac{3 u^6}{6} - \frac{u^7}{7}) = 35 u^4 - 84 u^5 + 70 u^6 - 20 u^7$.
92. Derivative 1: $-140 u^3 + 420 u^4 - 420 u^5 + 140 u^6 = -140 u^3 (1 - u)^3$.
93. Derivative 2: $-420 u^2 + 1680 u^3 - 2100 u^4 + 840 u^5 = -420 u^2 (1 - u)^2 (1 - 2 u)$.
94. Derivative 3: $-840 u + 5040 u^2 - 8400 u^3 + 4200 u^4 = -840 u (1 - u)(1 - 5 u + 5 u^2)$.
95. One-sided limits at $u = 0$: $\psi^{(r)}(0^-) = 0 = \lim_{u \downarrow 0} \psi^{(r)}(u)$ ($r = 1, 2, 3$).
96. By the MVT, $\psi^{(r)}(0) = 0$ exists for $r = 1, 2, 3$; identically $\psi^{(r)}(1) = 0$.
97. Boundedness of $M_r(\psi)$: continuous on $[0, 1]$ and $0$ outside $[0, 1]$, so $M_r(\psi) < \infty$.
98. Degenerate $\sigma_{n, k} = 0$: $X_{n, k} = 0$ a.s. and $Y_{n, k} = 0$, contributing $0$ to $S_n - T_n$ and line 57.
99. Check line 7: $X_{n, k}^2 \mathbf{1}_{\{|X_{n, k}| \le \varepsilon\}} \le \varepsilon^2$, and $\mathbb{E}[X_{n, k}^2 \mathbf{1}_{\{|X_{n, k}| > \varepsilon\}}] \le L_n(\varepsilon)$.
100. Check line 17 integral: $\int_0^\infty v e^{-v}\,\mathrm{d}v = [-v e^{-v}]_0^\infty + \int_0^\infty e^{-v}\,\mathrm{d}v = 1$.
101. Check line 18: $(4 / \sqrt{2\pi})^2 = 8 / \pi < 4$ since $\pi > 3.14 > 2$.
102. Check line 19 characteristic function: $\mathbb{E}[e^{i t \sigma_{n, k} Z_k}] = e^{-\frac{1}{2} \sigma_{n, k}^2 t^2}$ (including $\sigma_{n, k} = 0$).
103. Product over independent $Y_{n, k}$ gives $\exp(-\frac{1}{2} t^2 \sum \sigma_{n, k}^2) = \exp(-t^2/2)$.
104. Check line 24 at $x = 0$: $R_h(w, 0) = 0$, satisfying both bounds trivially.
105. Check line 24 at $x \neq 0$: $h \in C^3$ gives $\xi_1$ between $w$ and $w + x$ with $R_h(w, x) = \frac{1}{6} h'''(\xi_1) x^3$.
106. Check line 26 at $x \neq 0$: $h \in C^2$ gives $\xi_2$ with $h(w + x) - h(w) - h'(w) x = \frac{1}{2} h''(\xi_2) x^2$.
107. Check line 28: $|R_h| = \frac{1}{2} |h''(\xi_2) - h''(w)| x^2 \le M_2 x^2$.
108. Check line 31 endpoints: $U_{n, 0} = T_n$ and $U_{n, m_n} = S_n$.
109. Check line 35 telescoping: $\sum_{k=1}^{m_n} (h(U_{n, k}) - h(U_{n, k-1})) = h(S_n) - h(T_n)$.
110. Check line 40 integrability: $\mathbb{E}[|X_{n, k}|] \le (\mathbb{E}[X_{n, k}^2])^{1/2} = \sigma_{n, k} < \infty$.
111. Check lines 43-44 factorization: bounded measurable functions of $W_{n, k}$ times independent $L^1$ variables factor in expectation.
112. Check line 48: on $\{|X_{n, k}| \le \varepsilon\}$, $|X_{n, k}|^3 \le \varepsilon X_{n, k}^2$.
113. Check line 51: $\mathbb{E}[X_{n, k}^2 \mathbf{1}_{\{|X_{n, k}| \le \varepsilon\}}] \le \sigma_{n, k}^2$.
114. Check line 53: $\frac{M_3}{6} \cdot 2 \sigma_{n, k}^3 = \frac{M_3}{3} \sigma_{n, k} \cdot \sigma_{n, k}^2 \le \frac{M_3}{3} \delta_n \sigma_{n, k}^2$.
115. Check line 56 sums: $\sum \sigma_{n, k}^2 = 1$ collapses the $\varepsilon$ and $\delta_n$ terms cleanly.
116. Check line 59: $M_2, M_3$ depend only on $h$, not on $n$ or $\varepsilon$.
117. Check i.i.d. case $X_{n, k} = \xi_k / (\sigma \sqrt{n})$ ($\mathbb{E}[\xi_1] = 0, \mathbb{E}[\xi_1^2] = \sigma^2$):
118. $L_n(\varepsilon) = \sigma^{-2} \mathbb{E}[\xi_1^2 \mathbf{1}_{\{|\xi_1| > \varepsilon \sigma \sqrt{n}\}}] \to 0$ by dominated convergence.
119. Check non-i.i.d. weighted sign array $X_{n, k} = \pm a_{n, k}$ ($\sum a_{n, k}^2 = 1, \max a_{n, k} \to 0$):
120. Once $\max_k a_{n, k} \le \varepsilon$, $L_n(\varepsilon) = 0$ identically, giving $S_n \xrightarrow{d} \mathcal{N}(0, 1)$.
121. Check necessity of line 3: $X_{n, 1} = \pm 1$ and $X_{n, k} = 0$ ($k \ge 2$) has $L_n(1/2) = 1 \not\to 0$ and non-Gaussian $S_n$.
122. Check $x = t$ in line 79: $h_{t, \delta}^-(t) = \psi(1) = 0 \le 1 = \mathbf{1}_{(-\infty, t]}(t) = \psi(0) = h_{t, \delta}^+(t)$.
123. Check $x = t - \delta$: $h_{t, \delta}^-(t - \delta) = \psi(0) = 1 = \mathbf{1}_{(-\infty, t - \delta]}(t - \delta)$.
124. Check $x = t + \delta$: $h_{t, \delta}^+(t + \delta) = \psi(1) = 0 \le 1 = \mathbf{1}_{(-\infty, t + \delta]}(t + \delta)$.
125. Check line 84 limits: existence of $\lim \mathbb{E}[h_{t, \delta}^\pm(S_n)] = \mathbb{E}[h_{t, \delta}^\pm(Z)]$ gives both $\liminf$ and $\limsup$ bounds.
126. Check line 90 squeeze: $\Phi(t - \delta) \to \Phi(t)$ and $\Phi(t + \delta) \to \Phi(t)$ as $\delta \downarrow 0$.
127. Check $m_n \to \infty$: $1 = \sum_{k=1}^{m_n} \sigma_{n, k}^2 \le m_n \delta_n^2 \implies m_n \ge \delta_n^{-2} \to \infty$.
128. Check product-space invariance (line 12): $\mathbb{P}(S_n \le t)$ depends only on the marginal law of $(X_{n, 1}, \dots, X_{n, m_n})$.
129. Check strict decrease of $\psi$ on $(0, 1)$: $140 u^3 (1 - u)^3 > 0$ on $(0, 1)$, so $\psi'(u) < 0$.
130. Check line 71 algebra: $u^2 (1 - u)^2 (1 - 2 u) = u^2 (1 - 4 u + 5 u^2 - 2 u^3)$.
131. Check line 73 algebra: $u (1 - u)(1 - 5 u + 5 u^2) = u (1 - 6 u + 10 u^2 - 5 u^3)$.
132. Check line 64 arithmetic: $105 - 252 + 210 - 60 = 3$, and $3 / 420 = 1 / 140$.
133. Check line 67 sum: $1 - 35 + 84 - 70 + 20 = 105 - 105 = 0$.
134. Check line 55 triangle inequality: $|\mathbb{E}[h(S_n) - h(T_n)]| \le \sum (\mathbb{E}[|R_h(W_{n, k}, X_{n, k})|] + \mathbb{E}[|R_h(W_{n, k}, Y_{n, k})|])$.
135. Check line 15 at $\sigma_{n, k} = 0$: $\mathbb{E}[Y_{n, k}^2] = 0 = \sigma_{n, k}^2$ with zero division.
136. Check that no characteristic functions of $X_{n, k}$ were used in Stages 2-4.
137. Check that $\Phi'(u) = (2\pi)^{-1/2} e^{-u^2/2} \le (2\pi)^{-1/2}$ makes $\Phi$ globally Lipschitz.
138. Check uniform CDF convergence: pointwise convergence to continuous bounded $\Phi$ upgrades to $\sup_t |\mathbb{P}(S_n \le t) - \Phi(t)| \to 0$.
139. Check line 46 linearity of expectation: finite sum of $m_n$ integrable random variables.
140. Check line 37 joint independence: disjoint subsets of an independent family generate independent $\sigma$-algebras.
141. Check line 14 existence of $\gamma_n$: standard product Gaussian measure on $\mathbb{R}^{m_n}$.
142. Check line 58: $L_n(\varepsilon) \to 0$ and $\delta_n \to 0$ kill both $n$-dependent error terms in line 57.
143. Check line 60: $\frac{M_3}{6} \varepsilon \to 0$ as $\varepsilon \downarrow 0$ for any fixed $h \in C_b^3(\mathbb{R})$.
144. Combining Stages 1-4 proves $\lim_{n \to \infty} \mathbb{P}(S_n \le t) = \Phi(t)$ for every $t \in \mathbb{R}$.
145. This completes the proof.
