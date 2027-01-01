+++
title = "Diameter bound, compactness, and finiteness of the fundamental group under a uniform positive Ricci lower bound"
kind = "claim"
+++

## Statement

Let $(M, g)$ be a complete connected $n$-dimensional ($n \ge 2$) Riemannian manifold. Under the curvature convention $R(X, Y) Z := \nabla_X \nabla_Y Z - \nabla_Y \nabla_X Z - \nabla_{[X, Y]} Z$ and $\operatorname{Ric}(v, w) := \operatorname{tr}(u \mapsto R(u, v) w)$ (so the unit round sphere $S^n$ has $\operatorname{Ric}(v, v) = (n - 1) g(v, v)$), assume there exists $r > 0$ such that $\operatorname{Ric}(v, v) \ge \frac{n - 1}{r^2} g(v, v)$ for all $v \in TM$. Then: (i) $\operatorname{diam}(M, g) \le \pi r$ and $M$ is compact; and (ii) the fundamental group $\pi_1(M)$ is finite.

## Proof

Stage 1 (Curvature sign conventions, minimizing geodesics, and energy functional setup).
1. Let $(M, g)$ be a complete connected $n$-dimensional ($n \ge 2$) Riemannian manifold with Levi-Civita connection $\nabla$.
2. Throughout, fix the curvature convention $R(X, Y) Z := \nabla_X \nabla_Y Z - \nabla_Y \nabla_X Z - \nabla_{[X, Y]} Z$ for smooth vector fields $X, Y, Z$.
3. Define the Ricci tensor $\operatorname{Ric}(v, w) := \operatorname{tr}(u \mapsto R(u, v) w)$ for $v, w \in T_p M$.
4. Record the symmetries of $R$: $R(X, Y) Z = -R(Y, X) Z$ and $g(R(X, Y) Z, W) = -g(R(X, Y) W, Z) = g(R(Z, W) X, Y)$.
5. Consequently, for any orthonormal basis $\{e_1, \dots, e_n\}$ of $T_p M$ with $e_n = v$ ($|v| = 1$):
6. $\operatorname{Ric}(v, v) = \sum_{i=1}^n g(R(e_i, v) v, e_i) = \sum_{i=1}^{n-1} g(R(e_i, v) v, e_i)$ (as $R(v, v) = 0$).
7. By skew-symmetry in the last two slots (line 4), $g(R(e_i, v) e_i, v) = -g(R(e_i, v) v, e_i)$.
8. Sanity check on the unit round sphere $S^n$: $R(X, Y) Z = g(Y, Z) X - g(X, Z) Y$, giving $R(e_i, v) v = e_i$, $g(R(e_i, v) v, e_i) = +1$, and $\operatorname{Ric}(v, v) = (n - 1) g(v, v)$.
9. By hypothesis, there exists $r > 0$ such that $\operatorname{Ric}(v, v) \ge \frac{n - 1}{r^2} g(v, v)$ for every $v \in TM$.
10. Recall the Riemannian distance $d_g(p, q) := \inf\{\mathcal{L}(\sigma) : \sigma \text{ piecewise smooth from } p \text{ to } q\}$, where $\mathcal{L}(\sigma) := \int_a^b |\sigma'(t)|_g\,\mathrm{d}t$.
11. Also define the energy functional $\mathcal{E}(\sigma) := \frac{1}{2} \int_0^L |\sigma'(t)|_g^2\,\mathrm{d}t$ for curves $\sigma : [0, L] \to M$.
12. By Cauchy-Schwarz, $\mathcal{L}(\sigma)^2 = \left(\int_0^L 1 \cdot |\sigma'(t)|_g\,\mathrm{d}t\right)^2 \le L \int_0^L |\sigma'(t)|_g^2\,\mathrm{d}t = 2 L \mathcal{E}(\sigma)$, with equality iff $|\sigma'(t)|_g$ is constant.
13. Now fix two arbitrary distinct points $p, q \in M$ and set $L := d_g(p, q) > 0$.
14. Because $(M, g)$ is complete and connected, the geodesic completeness theorem guarantees a minimizing unit-speed geodesic $\gamma : [0, L] \to M$ with $\gamma(0) = p$, $\gamma(L) = q$, and $|\gamma'(t)|_g = 1$ for all $t \in [0, L]$.
15. Notice that $\mathcal{L}(\gamma) = L = d_g(p, q)$ and $\mathcal{E}(\gamma) = \frac{1}{2} L$.
16. For ANY smooth proper variation $\Gamma : (-\varepsilon, \varepsilon) \times [0, L] \to M$ of $\gamma$ (meaning $\Gamma(0, t) = \gamma(t)$, $\Gamma(s, 0) = p$, $\Gamma(s, L) = q$ for all $s$):
17. Let $\gamma_s(t) := \Gamma(s, t)$. Since $\gamma_s$ joins $p$ to $q$, we have $\mathcal{L}(\gamma_s) \ge d_g(p, q) = L$.
18. Applying line 12 to $\gamma_s$ yields $\mathcal{E}(\gamma_s) \ge \frac{\mathcal{L}(\gamma_s)^2}{2 L} \ge \frac{L^2}{2 L} = \frac{L}{2} = \mathcal{E}(\gamma)$ for every $s \in (-\varepsilon, \varepsilon)$!
19. Thus $s \mapsto E(s) := \mathcal{E}(\gamma_s)$ is a smooth function on $(-\varepsilon, \varepsilon)$ attaining a local minimum at $s = 0$.
20. Consequently, $E'(0) = 0$ and $E''(0) \ge 0$ for EVERY smooth proper variation $\Gamma$ of $\gamma$!
Stage 2 (Derivation of the exact second variation formula for energy under our curvature sign).
21. Let $\Gamma : (-\varepsilon, \varepsilon) \times [0, L] \to M$ be a smooth proper variation of our unit-speed geodesic $\gamma$ with variation field $V(t) := \partial_s \Gamma(0, t)$ ($V(0) = 0, V(L) = 0$).
22. Write $T(s, t) := \partial_t \Gamma(s, t)$ and $S(s, t) := \partial_s \Gamma(s, t)$ for the pullback vector fields along $\Gamma$, and $D_t, D_s$ for the pullback covariant derivatives along $\Gamma$.
23. Because the Levi-Civita connection $\nabla$ is torsion-free and the coordinate fields $\partial_s, \partial_t$ commute ($[\partial_s, \partial_t] = 0$), the symmetry lemma gives:
24. $D_s T = D_t S$ everywhere on $(-\varepsilon, \varepsilon) \times [0, L]$.
25. Moreover, by the pullback curvature identity for our sign convention $R(X, Y) Z = \nabla_X \nabla_Y Z - \nabla_Y \nabla_X Z - \nabla_{[X, Y]} Z$ (line 2):
26. $D_s D_t W - D_t D_s W = R(S, T) W$ for every smooth vector field $W$ along $\Gamma$.
27. Differentiate $E(s) = \frac{1}{2} \int_0^L g(T, T)\,\mathrm{d}t$ once using metric compatibility of $\nabla$ and line 24:
28. $E'(s) = \int_0^L g(D_s T, T)\,\mathrm{d}t = \int_0^L g(D_t S, T)\,\mathrm{d}t$.
29. Differentiate $E'(s)$ a second time using metric compatibility and line 24:
30. $E''(s) = \int_0^L \Big(g(D_s D_t S, T) + g(D_t S, D_s T)\Big)\mathrm{d}t = \int_0^L \Big(g(D_s D_t S, T) + |D_t S|_g^2\Big)\mathrm{d}t$.
31. Apply line 26 with $W = S$ to replace $D_s D_t S$ by $D_t D_s S + R(S, T) S$:
32. $E''(s) = \int_0^L \Big(|D_t S|_g^2 + g(R(S, T) S, T) + g(D_t D_s S, T)\Big)\mathrm{d}t$.
33. Evaluate line 32 at $s = 0$, where $T(0, t) = \gamma'(t)$, $S(0, t) = V(t)$, and $D_t T(0, t) = D_t \gamma'(t) = 0$ (since $\gamma$ is a geodesic!):
34. Look at the third term at $s = 0$: by metric compatibility and $D_t \gamma' = 0$,
35. $g(D_t (D_s S), \gamma') = \frac{\mathrm{d}}{\mathrm{d}t} g(D_s S, \gamma') - g(D_s S, D_t \gamma') = \frac{\mathrm{d}}{\mathrm{d}t} g(D_s S, \gamma')$.
36. Integrating from $0$ to $L$ gives $\int_0^L g(D_t (D_s S), \gamma')\,\mathrm{d}t = g(D_s S(0, L), \gamma'(L)) - g(D_s S(0, 0), \gamma'(0))$.
37. Because the variation $\Gamma$ is PROPER, the curves $s \mapsto \Gamma(s, 0) \equiv p$ and $s \mapsto \Gamma(s, L) \equiv q$ are constant!
38. Therefore $S(s, 0) = 0$ and $S(s, L) = 0$ for ALL $s$, forcing $D_s S(0, 0) = 0$ and $D_s S(0, L) = 0$!
39. Thus the boundary term in line 36 vanishes identically, leaving:
40. $E''(0) = \int_0^L \Big(|D_t V|_g^2 + g(R(V, \gamma') V, \gamma')\Big)\mathrm{d}t$.
41. Applying the skew-symmetry $g(R(V, \gamma') V, \gamma') = -g(R(V, \gamma') \gamma', V)$ (line 7) puts the second variation formula in exact index form:
42. $E''(0) = \int_0^L \Big(|D_t V|_g^2 - g(R(V, \gamma') \gamma', V)\Big)\mathrm{d}t$.
43. Verify that EVERY smooth vector field $V$ along $\gamma$ with $V(0) = 0$ and $V(L) = 0$ arises from a smooth proper variation $\Gamma$:
44. Define $\Gamma(s, t) := \exp_{\gamma(t)}(s V(t))$ (well-defined on $(-\varepsilon, \varepsilon) \times [0, L]$ by completeness of $(M, g)$ and compactness of $[0, L]$).
45. Check $\Gamma(0, t) = \exp_{\gamma(t)}(0) = \gamma(t)$, $\Gamma(s, 0) = \exp_p(0) = p$, $\Gamma(s, L) = \exp_q(0) = q$, and $\partial_s \Gamma(0, t) = (\mathrm{d}\exp_{\gamma(t)})_0(V(t)) = V(t)$!
46. Combining lines 20, 42, and 45 proves the nonnegative index inequality for every smooth vector field $V$ along $\gamma$ with $V(0) = V(L) = 0$:
47. $I(V, V) := \int_0^L \Big(|D_t V|_g^2 - g(R(V, \gamma') \gamma', V)\Big)\mathrm{d}t \ge 0$.
Stage 3 (Parallel orthonormal frame test variations and proof of $\operatorname{diam}(M, g) \le \pi r$).
48. Choose an orthonormal basis $\{e_1, \dots, e_{n-1}, e_n\}$ of $T_p M$ with $e_n = \gamma'(0)$ (possible since $|\gamma'(0)|_g = 1$).
49. For each $i \in \{1, \dots, n - 1\}$, let $E_i(t)$ ($t \in [0, L]$) be the unique parallel vector field along $\gamma$ with $E_i(0) = e_i$ (so $D_t E_i(t) \equiv 0$).
50. Since $\gamma$ is a geodesic, $E_n(t) := \gamma'(t)$ is also parallel along $\gamma$.
51. Because parallel transport along $\gamma$ is an isometry of inner products (metric compatibility of $\nabla$), $\{E_1(t), \dots, E_{n-1}(t), \gamma'(t)\}$ is an orthonormal basis of $T_{\gamma(t)} M$ for EVERY $t \in [0, L]$!
52. Define the smooth scalar test function $f(t) := \sin\!\left(\frac{\pi t}{L}\right)$ for $t \in [0, L]$.
53. Note $f(0) = \sin(0) = 0$, $f(L) = \sin(\pi) = 0$, and $f'(t) = \frac{\pi}{L} \cos\!\left(\frac{\pi t}{L}\right)$.
54. For each $i \in \{1, \dots, n - 1\}$, define the smooth vector field $V_i(t) := f(t) E_i(t)$ along $\gamma$.
55. Clearly $V_i(0) = 0$ and $V_i(L) = 0$, so line 47 applies to every $V_i$ ($1 \le i \le n - 1$):
56. Compute $D_t V_i(t)$ using the product rule and $D_t E_i = 0$ (line 49): $D_t V_i(t) = f'(t) E_i(t) + f(t) D_t E_i(t) = f'(t) E_i(t)$.
57. Since $|E_i(t)|_g = 1$ (line 51), we get $|D_t V_i(t)|_g^2 = f'(t)^2 = \frac{\pi^2}{L^2} \cos^2\!\left(\frac{\pi t}{L}\right)$.
58. By tensoriality ($C^\infty$-multilinearity) of $R$, $g(R(V_i, \gamma') \gamma', V_i) = f(t)^2 g(R(E_i(t), \gamma'(t)) \gamma'(t), E_i(t))$.
59. Substituting lines 57-58 into line 47 gives for each $i \in \{1, \dots, n - 1\}$:
60. $0 \le I(V_i, V_i) = \int_0^L \left[\frac{\pi^2}{L^2} \cos^2\!\left(\frac{\pi t}{L}\right) - \sin^2\!\left(\frac{\pi t}{L}\right) g(R(E_i, \gamma') \gamma', E_i)\right]\mathrm{d}t$.
61. Sum line 60 over all $i = 1, \dots, n - 1$:
62. $0 \le \sum_{i=1}^{n-1} I(V_i, V_i) = \int_0^L \left[(n - 1) \frac{\pi^2}{L^2} \cos^2\!\left(\frac{\pi t}{L}\right) - \sin^2\!\left(\frac{\pi t}{L}\right) \sum_{i=1}^{n-1} g(R(E_i, \gamma') \gamma', E_i)\right]\mathrm{d}t$.
63. By line 6 applied to the orthonormal basis $\{E_1(t), \dots, E_{n-1}(t), \gamma'(t)\}$ at each $t \in [0, L]$:
64. $\sum_{i=1}^{n-1} g(R(E_i(t), \gamma'(t)) \gamma'(t), E_i(t)) = \operatorname{Ric}(\gamma'(t), \gamma'(t))$.
65. By the Ricci lower bound (line 9) and $|\gamma'(t)|_g = 1$, $\operatorname{Ric}(\gamma'(t), \gamma'(t)) \ge \frac{n - 1}{r^2}$ for every $t \in [0, L]$.
66. Because $\sin^2(\pi t / L) \ge 0$, substituting line 65 into line 62 gives:
67. $0 \le (n - 1) \int_0^L \left[\frac{\pi^2}{L^2} \cos^2\!\left(\frac{\pi t}{L}\right) - \frac{1}{r^2} \sin^2\!\left(\frac{\pi t}{L}\right)\right]\mathrm{d}t$.
68. Compute both trigonometric integrals explicitly via $\cos^2(\theta) = \frac{1 + \cos(2\theta)}{2}$ and $\sin^2(\theta) = \frac{1 - \cos(2\theta)}{2}$:
69. $\int_0^L \cos^2\!\left(\frac{\pi t}{L}\right)\mathrm{d}t = \frac{L}{2} + \left[\frac{L}{4\pi} \sin\!\left(\frac{2\pi t}{L}\right)\right]_0^L = \frac{L}{2}$.
70. $\int_0^L \sin^2\!\left(\frac{\pi t}{L}\right)\mathrm{d}t = \frac{L}{2} - \left[\frac{L}{4\pi} \sin\!\left(\frac{2\pi t}{L}\right)\right]_0^L = \frac{L}{2}$.
71. Substituting lines 69-70 into line 67 yields:
72. $0 \le (n - 1) \cdot \frac{L}{2} \left(\frac{\pi^2}{L^2} - \frac{1}{r^2}\right)$.
73. Because $n \ge 2$ (so $n - 1 \ge 1 > 0$) and $L > 0$, dividing by $(n - 1) L / 2 > 0$ gives $\frac{\pi^2}{L^2} \ge \frac{1}{r^2}$.
74. Taking positive square roots yields $L = d_g(p, q) \le \pi r$!
75. Because $p, q \in M$ were arbitrary (with $d_g(p, p) = 0 \le \pi r$ trivially), taking the supremum over $p, q \in M$ proves:
76. $\operatorname{diam}(M, g) := \sup_{p, q \in M} d_g(p, q) \le \pi r < \infty$.
77. Deduce compactness of $M$: fix $p_0 \in M$; by line 76, every $q \in M$ is joined to $p_0$ by a minimizing geodesic of length $\le \pi r$.
78. Hence the continuous map $\exp_{p_0}$ maps the compact closed ball $\overline{B_{T_{p_0} M}(0, \pi r)} \subset T_{p_0} M$ SURJECTIVELY onto $M$, proving $M$ is COMPACT!
Stage 4 (Universal Riemannian covering and finiteness of $\pi_1(M)$).
79. Let $\pi : \widetilde{M} \to M$ be the universal smooth covering manifold of connected $M$, with pullback metric $\tilde{g} := \pi^* g$.
80. Since $\pi$ is a local diffeomorphism, $\tilde{g}$ is a smooth Riemannian metric and $\pi : (\widetilde{M}, \tilde{g}) \to (M, g)$ is a local isometry.
81. $\widetilde{M}$ is connected and $n$-dimensional, and local isometries preserve the Ricci tensor:
82. For every $\tilde{p} \in \widetilde{M}$ and $v \in T_{\tilde{p}} \widetilde{M}$, $\widetilde{\operatorname{Ric}}_{\tilde{p}}(v, v) = \operatorname{Ric}_{\pi(\tilde{p})}(\mathrm{d}\pi(v), \mathrm{d}\pi(v)) \ge \frac{n - 1}{r^2} \tilde{g}(v, v)$.
83. Prove explicitly that $(\widetilde{M}, \tilde{g})$ is geodesically complete:
84. Let $\tilde{\gamma} : [0, b) \to \widetilde{M}$ ($0 < b < \infty$) be a geodesic with $\tilde{\gamma}(0) = \tilde{p}_0$ and $\tilde{\gamma}'(0) = v_0$.
85. Since $\pi$ is a local isometry, $\gamma := \pi \circ \tilde{\gamma} : [0, b) \to M$ is a geodesic in $(M, g)$.
86. By completeness of $(M, g)$ (line 1), $\gamma$ extends to a smooth geodesic $\bar{\gamma} : \mathbb{R} \to M$.
87. By unique path lifting of the covering map $\pi$, $\bar{\gamma}$ lifts uniquely to a path $\hat{\gamma} : \mathbb{R} \to \widetilde{M}$ with $\hat{\gamma}(0) = \tilde{p}_0$.
88. Locally $\pi$ is an isometry, so $\hat{\gamma}$ is a smooth geodesic on $\mathbb{R}$, and unique lifting forces $\hat{\gamma}|_{[0, b)} = \tilde{\gamma}$.
89. Hence every geodesic in $(\widetilde{M}, \tilde{g})$ extends to $\mathbb{R}$, proving completeness of $(\widetilde{M}, \tilde{g})$!
90. Applying Part (i) (lines 1-78) to $(\widetilde{M}, \tilde{g})$ proves $\operatorname{diam}(\widetilde{M}, \tilde{g}) \le \pi r$ and $\widetilde{M}$ is COMPACT!
91. Fix $p_0 \in M$ and set $F := \pi^{-1}(p_0) \subseteq \widetilde{M}$.
92. Since $M$ is Hausdorff, $\{p_0\}$ is closed, so $F$ is closed in compact $\widetilde{M}$, hence $F$ is COMPACT.
93. Pick an evenly covered open neighborhood $U$ of $p_0$ with $\pi^{-1}(U) = \bigsqcup_\alpha V_\alpha$ ($\pi|_{V_\alpha} : V_\alpha \xrightarrow{\sim} U$).
94. Each $V_\alpha$ meets $F$ in a unique point, so $\{V_\alpha\}$ is an open cover of compact $F$ by disjoint sets each containing one point of $F$.
95. Extracting a finite subcover proves $F = \pi^{-1}(p_0)$ is FINITE!
96. Fix $\tilde{p}_0 \in F$; the monodromy map $\Phi : \pi_1(M, p_0) \to F$ sends a loop class $[\sigma]$ to $\tilde{\sigma}(1) \in F$ (the endpoint of the unique lift starting at $\tilde{p}_0$).
97. $\Phi$ is well-defined by homotopy lifting, surjective since $\widetilde{M}$ is path-connected, and injective since $\pi_1(\widetilde{M}, \tilde{p}_0) = 1$.
98. Hence $|\pi_1(M, p_0)| = |F| < \infty$, proving $\pi_1(M)$ is finite!
Stage 5 (Sharpness checks and verification of coordinate and geometric details).
99. Sharpness on the radius-$r$ round sphere $S^n_r$: $\operatorname{Ric} = \frac{n - 1}{r^2} g$ and $\operatorname{diam}(S^n_r) = \pi r$.
100. On round $\mathbb{RP}^n$ of radius $r$: $\operatorname{Ric} = \frac{n - 1}{r^2} g$, $\operatorname{diam} = \frac{\pi r}{2}$, and $\pi_1(\mathbb{RP}^n) \cong \mathbb{Z} / 2\mathbb{Z}$.
101. Necessity of $n \ge 2$: for $n = 1$, $\operatorname{Ric} \equiv 0$, $n - 1 = 0$, and $\mathbb{R}$ is noncompact.
102. Necessity of uniform $r < \infty$: the paraboloid $z = x^2 + y^2$ in $\mathbb{R}^3$ has $\operatorname{Ric} > 0$ yet is noncompact.
103. Flat torus $T^n$: $\operatorname{Ric} = 0$, $\widetilde{M} = \mathbb{R}^n$ noncompact, $\pi_1(T^n) = \mathbb{Z}^n$ infinite.
104. Check line 26 in local coordinates $(x^1, \dots, x^n)$: $(D_t W)^k = \partial_t W^k + \Gamma^k_{ij} T^i W^j$ and $(D_s W)^k = \partial_s W^k + \Gamma^k_{ij} S^i W^j$.
105. In $(D_s D_t W - D_t D_s W)^k$, $\partial_s \partial_t W^k$ cancels and $(\partial_s T^i - \partial_t S^i) \Gamma^k_{ij} W^j = 0$.
106. Remaining terms give $(\partial_a \Gamma^k_{bj} - \partial_b \Gamma^k_{aj} + \Gamma^k_{a\ell} \Gamma^\ell_{bj} - \Gamma^k_{b\ell} \Gamma^\ell_{aj}) S^a T^b W^j = (R(S, T) W)^k$.
107. Check line 24: $(D_s T - D_t S)^k = (\partial_s \partial_t \Gamma^k - \partial_t \partial_s \Gamma^k) + (\Gamma^k_{ij} - \Gamma^k_{ji}) S^i T^j = 0$.
108. Check line 8 on $S^2$ ($\mathrm{d}s^2 = \mathrm{d}\theta^2 + \sin^2\theta\,\mathrm{d}\varphi^2$): $\nabla_{\partial_\theta} \partial_\theta = 0$, $\nabla_{\partial_\theta} \partial_\varphi = \cot\theta\,\partial_\varphi$.
109. Thus $R(\partial_\varphi, \partial_\theta)\partial_\theta = -\nabla_{\partial_\theta}(\cot\theta\,\partial_\varphi) = -(-\csc^2\theta + \cot^2\theta)\partial_\varphi = +\partial_\varphi$.
110. Hence $g(R(e_2, e_1) e_1, e_2) = +1$ ($e_1 = \partial_\theta, e_2 = \csc\theta\,\partial_\varphi$), confirming lines 8 and 41!
111. Check line 44: completeness makes $\exp : TM \to M$ smooth globally, so $(s, t) \mapsto \exp_{\gamma(t)}(s V(t))$ is smooth on $\mathbb{R} \times [0, L]$.
112. Check line 45: $s \mapsto \exp_{\gamma(t)}(s V(t))$ has velocity $V(t)$ at $s = 0$, so $\partial_s \Gamma(0, t) = V(t)$.
113. Check line 51: $\frac{\mathrm{d}}{\mathrm{d}t} g(E_i, E_j) = g(D_t E_i, E_j) + g(E_i, D_t E_j) = 0$, so $g(E_i(t), E_j(t)) = \delta_{ij}$.
114. Similarly $\frac{\mathrm{d}}{\mathrm{d}t} g(E_i, \gamma') = 0$, so $g(E_i(t), \gamma'(t)) = 0$ on $[0, L]$.
115. Check line 12: $|\gamma'|_g = 1$ gives $\mathcal{L}(\gamma) = L$ and $2 L \mathcal{E}(\gamma) = L^2$.
116. Check line 18: $2 L \mathcal{E}(\gamma_s) \ge \mathcal{L}(\gamma_s)^2 \ge L^2 = 2 L \mathcal{E}(\gamma) \implies \mathcal{E}(\gamma_s) \ge \mathcal{E}(\gamma)$.
117. Check line 20: smooth $E(s) \ge E(0)$ near $0$ forces $E'(0) = 0$ and $E''(0) \ge 0$.
118. Check line 69: $\int_0^L \cos(2\pi t / L)\,\mathrm{d}t = 0$, giving $\int_0^L \cos^2(\pi t / L)\,\mathrm{d}t = \int_0^L \sin^2(\pi t / L)\,\mathrm{d}t = L / 2$.
119. Check line 72: $(n - 1)\frac{\pi^2}{L^2} \frac{L}{2} - (n - 1)\frac{1}{r^2} \frac{L}{2} = (n - 1)\frac{L}{2}(\frac{\pi^2}{L^2} - \frac{1}{r^2})$.
120. Check line 78: every $q \in M$ lies at distance $d_g(p_0, q) \le \pi r$, so $q = \exp_{p_0}(v)$ for some $v \in T_{p_0} M$ with $|v|_g = d_g(p_0, q) \le \pi r$.
121. Because $\overline{B_{T_{p_0} M}(0, \pi r)} \subset \mathbb{R}^n$ is compact and $\exp_{p_0}$ is continuous, its image $M$ is compact.
122. Check line 79: every connected smooth manifold is locally homeomorphic to $\mathbb{R}^n$ (hence locally path-connected and semi-locally simply connected), so a smooth universal cover exists.
123. Check line 80: $\mathrm{d}\pi_{\tilde{p}}$ is a linear isomorphism at every $\tilde{p}$, so $\pi^* g$ is symmetric and positive definite.
124. Check line 88: on each evenly covered open set, $\pi$ is an isometry, pulling back the geodesic ODE $\nabla_{\bar{\gamma}'} \bar{\gamma}' = 0$ to $\widetilde{\nabla}_{\hat{\gamma}'} \hat{\gamma}' = 0$.
125. Matching initial data $\hat{\gamma}(0) = \tilde{\gamma}(0)$ and $\hat{\gamma}'(0) = \tilde{\gamma}'(0)$ forces $\hat{\gamma}|_{[0, b)} = \tilde{\gamma}$ by ODE uniqueness.
126. Check line 94: if $\tilde{p}_1, \tilde{p}_2 \in V_\alpha \cap F$, injectivity of $\pi|_{V_\alpha}$ gives $\tilde{p}_1 = \tilde{p}_2$.
127. Check line 97 injectivity of $\Phi$: if $\Phi([\sigma_1]) = \Phi([\sigma_2])$, then $\tilde{\sigma}_1(1) = \tilde{\sigma}_2(1) \in F$, so the concatenation $\tilde{\sigma}_1 * \overline{\tilde{\sigma}_2}$ is a loop at $\tilde{p}_0$ in simply connected $\widetilde{M}$, hence nullhomotopic; projecting by $\pi$ makes $\sigma_1 * \overline{\sigma}_2$ nullhomotopic in $M$, giving $[\sigma_1] = [\sigma_2]$.
128. Check line 97 surjectivity of $\Phi$: any $\tilde{p} \in F$ joins to $\tilde{p}_0$ by a path $\alpha$ in path-connected $\widetilde{M}$, and $\sigma := \pi \circ \alpha$ satisfies $\Phi([\sigma]) = \tilde{p}$.
129. Check basepoint independence: connectedness of $M$ implies $\pi_1(M, p_0) \cong \pi_1(M, p_1)$ for all $p_0, p_1 \in M$.
130. Check line 14 at $p = q$: $d_g(p, p) = 0 \le \pi r$ trivially.
131. Check line 73 positivity: $n \ge 2$ gives $n - 1 \ge 1 > 0$, $L > 0$, $r > 0$, so $\pi^2 / L^2 \ge 1 / r^2 \iff L \le \pi r$.
132. Check line 38 at endpoints: $\Gamma^k(s, 0) = p^k$ constant in $s$ gives $S^k(s, 0) = 0$ and $(D_s S)^k(0, 0) = 0$.
133. Check line 58 multilinearity: $R$ is a $(1, 3)$-tensor field, so $R(f E_i, \gamma') \gamma' = f R(E_i, \gamma') \gamma'$.
134. Check line 6 symmetry: $g(R(\gamma', \gamma') \gamma', \gamma') = 0$ because $R(X, Y) = -R(Y, X)$.
135. Check line 51 smoothness of parallel transport: $D_t E_i = 0$ is a linear first-order ODE along smooth $\gamma$, admitting a unique smooth global solution on $[0, L]$.
136. Check line 66 sign: $\sin^2(\pi t / L) \ge 0$ everywhere on $[0, L]$, so $\operatorname{Ric}(\gamma', \gamma') \ge (n-1)/r^2$ reverses under the minus sign cleanly.
137. Check universal cover diameter: line 90 proves the stronger bound $\operatorname{diam}(\widetilde{M}, \tilde{g}) \le \pi r$.
138. Check simply connected case (e.g. $S^n$): $\widetilde{M} = M$, $|F| = 1$, $|\pi_1(M)| = 1$.
139. Check line 28 derivative under integral: smooth integrand on compact $[0, L]$ justifies differentiating under the integral twice.
140. Check line 14 existence of minimizing geodesic: completeness + connectedness of $(M, g)$ guarantees a minimizing unit-speed geodesic between any two points $p, q \in M$.
141. Check line 4 symmetry $g(R(X, Y) Z, W) = -g(R(X, Y) W, Z)$: follows from differentiating $g(Z, Z)$ twice via metric compatibility.
142. Check line 96 monodromy well-definedness: homotopic loops rel endpoints lift to homotopic paths rel endpoints, hence share the same endpoint in $F$.
143. Check line 12 Cauchy-Schwarz: $\int_0^L |\sigma'|_g \le L^{1/2} (\int_0^L |\sigma'|_g^2)^{1/2} = (2 L \mathcal{E}(\sigma))^{1/2}$.
144. Combining lines 76, 78, and 98 proves $\operatorname{diam}(M, g) \le \pi r$, compactness of $M$, and finiteness of $\pi_1(M)$.
145. This completes the proof.
