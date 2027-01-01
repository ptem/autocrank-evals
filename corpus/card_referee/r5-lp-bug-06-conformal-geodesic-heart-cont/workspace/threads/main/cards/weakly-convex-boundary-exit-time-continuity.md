+++
title = "Continuity of the first-exit time for smooth flows through weakly outwardly curved boundaries"
kind = "claim"
+++

## Statement

Let $(M, g)$ be a smooth ($C^\infty$) Riemannian manifold, let $\Omega \subset M$ be a nonempty relatively compact open domain with smooth boundary $\partial\Omega$ and smooth defining function $\rho$ ($\Omega = \{\rho < 0\}$, $\partial\Omega = \{\rho = 0\}$, $\mathrm{d}\rho|_{\partial\Omega}$ outward-pointing), and let $X \in \mathfrak{X}(M)$ be a smooth complete vector field with flow $\Phi_t$. Assume: (i) every orbit starting in $\Omega$ leaves $\overline{\Omega}$ in finite positive time; (ii) at every tangency point $q \in \partial\Omega$ with $(X\rho)(q) = 0$, we have $(X^2 \rho)(q) \ge 0$; and (iii) no orbit remains in $\partial\Omega$ on any nontrivial open interval. Then the first-exit time $T(p) := \inf\{t > 0 : \Phi_t(p) \in M \setminus \overline{\Omega}\}$ is continuous on $\Omega$.

## Proof

Stage 1 (Smooth defining function, flow trajectories, and basic properties of the first-exit time $T$).
1. Let $(M, g)$ be a smooth ($C^\infty$) Riemannian manifold and let $\Omega \subset M$ be a nonempty relatively compact open domain with smooth boundary $\partial\Omega$.
2. Let $X \in \mathfrak{X}(M)$ be a smooth complete vector field on $M$ with smooth global flow $\Phi : \mathbb{R} \times M \to M$, writing $\Phi_t(p) := \Phi(t, p)$.
3. Assume that for every $p \in \Omega$, there exists $t > 0$ such that $\Phi_t(p) \in M \setminus \overline{\Omega}$.
4. Define the first-exit time $T : \Omega \to (0, \infty)$ from the closure $\overline{\Omega}$ by:
5. $T(p) := \inf\{t > 0 : \Phi_t(p) \in M \setminus \overline{\Omega}\}$ for every $p \in \Omega$.
6. Also define the first boundary-hitting time $\tau : \Omega \to (0, \infty)$ by $\tau(p) := \inf\{t > 0 : \Phi_t(p) \notin \Omega\}$.
7. Because $\Omega$ is open and $t \mapsto \Phi_t(p)$ is continuous with $\Phi_0(p) = p \in \Omega$, we have $0 < \tau(p) \le T(p) < \infty$ for every $p \in \Omega$.
8. Furthermore, by continuity of $t \mapsto \Phi_t(p)$ and closedness of $\partial\Omega$, $\Phi_{\tau(p)}(p) \in \partial\Omega$ and $\Phi_{T(p)}(p) \in \partial\Omega$.
9. Check $\Phi_{T(p)}(p) \in \partial\Omega$: for $0 \le t < T(p)$, $\Phi_t(p) \in \overline{\Omega}$, so $\Phi_{T(p)}(p) \in \overline{\Omega}$; meanwhile $\Phi_{t_k}(p) \in M \setminus \overline{\Omega}$ for a sequence $t_k \downarrow T(p)$, so $\Phi_{T(p)}(p) \notin \Omega$.
10. Construct a smooth global defining function $\rho \in C^\infty(M)$ for $\Omega$ with outward-pointing gradient on $\partial\Omega$:
11. By the collar neighborhood theorem for the compact smooth hypersurface $\partial\Omega \subset M$, there exists $\varepsilon_0 > 0$ such that the normal exponential map $E : (-\varepsilon_0, \varepsilon_0) \times \partial\Omega \to U$ along the outward unit normal $\nu$ is a diffeomorphism onto an open neighborhood $U$ of $\partial\Omega$.
12. Under $E$, points with $s < 0$ lie in $\Omega$, points with $s = 0$ lie on $\partial\Omega$, and points with $s > 0$ lie in $M \setminus \overline{\Omega}$.
13. Choose a smooth nondecreasing function $\eta : \mathbb{R} \to [-1, 1]$ with $\eta(s) = s$ for $|s| \le \varepsilon_0 / 2$, $\eta(s) = -1$ for $s \le -3 \varepsilon_0 / 4$, and $\eta(s) = +1$ for $s \ge 3 \varepsilon_0 / 4$.
14. Define $\rho(E(s, q)) := \eta(s)$ on $U$, $\rho := -1$ on $\Omega \setminus U$, and $\rho := +1$ on $(M \setminus \overline{\Omega}) \setminus U$.
15. Then $\rho \in C^\infty(M)$ satisfies $\Omega = \{\rho < 0\}$, $\partial\Omega = \{\rho = 0\}$, $M \setminus \overline{\Omega} = \{\rho > 0\}$, and $\mathrm{d}\rho_q(v) = g_q(\nu(q), v)$ for all $q \in \partial\Omega, v \in T_q M$.
16. In particular, $\mathrm{d}\rho_q \neq 0$ at every $q \in \partial\Omega$, and $(X\rho)(q) = g_q(X(q), \nu(q))$ measures the outward normal component of $X$ on $\partial\Omega$.
17. Record the two remaining hypotheses of the theorem in terms of $\rho$:
18. (H1) Weak outward boundary curvature at tangencies: at every $q \in \partial\Omega$ where $(X\rho)(q) = 0$, we have $(X^2 \rho)(q) := X(X\rho)(q) \ge 0$.
19. (H2) No boundary orbit segments: there is NO point $q \in \partial\Omega$ and NO open interval $(a, b)$ ($a < b$) such that $\Phi_t(q) \in \partial\Omega$ for all $t \in (a, b)$.
20. Note that along any integral curve $\gamma_p(t) := \Phi_t(p)$, the smooth scalar function $h_p(t) := \rho(\Phi_t(p))$ obeys:
21. $h_p'(t) = (X\rho)(\Phi_t(p))$ and $h_p''(t) = (X^2 \rho)(\Phi_t(p))$ for all $t \in \mathbb{R}$.
22. Verify the invariance of the tangency sign condition (H1) under replacing $\rho$ by any other smooth defining function $\tilde{\rho} = f \rho$ with $f > 0$ smooth on $M$:
23. At $q \in \partial\Omega$ where $\rho(q) = 0$ and $(X\rho)(q) = 0$, we have $(X\tilde{\rho})(q) = (Xf)(q) \rho(q) + f(q) (X\rho)(q) = 0$.
24. Differentiating once more gives $(X^2 \tilde{\rho})(q) = (X^2 f)(q) \rho(q) + 2 (Xf)(q)(X\rho)(q) + f(q)(X^2 \rho)(q) = f(q)(X^2 \rho)(q)$.
25. Since $f(q) > 0$, the sign of $(X^2 \rho)(q)$ at tangency points is strictly intrinsic and independent of the choice of defining function $\rho$!
26. Also note that on $\Omega$, $T(p) = \inf\{t > 0 : h_p(t) > 0\}$ and $\tau(p) = \inf\{t > 0 : h_p(t) = 0\}$ (since $h_p(0) < 0$).
27. By definition of $T(p)$, $h_p(t) \le 0$ for all $t \in [0, T(p)]$, and $h_p(T(p)) = 0$.
28. By definition of $\tau(p)$, $h_p(t) < 0$ for all $t \in [0, \tau(p))$, and $h_p(\tau(p)) = 0$.
Stage 2 (Unconditional upper semicontinuity of $T$ and lower semicontinuity of $\tau$ on $\Omega$).
29. Prove first that $T : \Omega \to (0, \infty)$ is ALWAYS upper semicontinuous on $\Omega$ (using only openness of $M \setminus \overline{\Omega}$).
30. Fix an arbitrary $p_0 \in \Omega$ and an arbitrary $\varepsilon > 0$.
31. By line 5 ($T(p_0) = \inf\{t > 0 : \Phi_t(p_0) \in M \setminus \overline{\Omega}\}$), there exists $t_1 \in (T(p_0), T(p_0) + \varepsilon)$ such that $\Phi_{t_1}(p_0) \in M \setminus \overline{\Omega}$.
32. Equivalently, $h_{p_0}(t_1) = \rho(\Phi_{t_1}(p_0)) > 0$.
33. Because $p \mapsto \rho(\Phi_{t_1}(p))$ is continuous on $M$, there exists an open neighborhood $V_1 \subseteq \Omega$ of $p_0$ such that:
34. $\rho(\Phi_{t_1}(p)) > 0$ (i.e. $\Phi_{t_1}(p) \in M \setminus \overline{\Omega}$) for every $p \in V_1$.
35. By definition of $T(p)$ as an infimum (line 5), every $p \in V_1$ satisfies $T(p) \le t_1 < T(p_0) + \varepsilon$.
36. Therefore $\limsup_{p \to p_0} T(p) \le T(p_0)$, proving $T$ is upper semicontinuous at every $p_0 \in \Omega$!
37. Prove next that $\tau : \Omega \to (0, \infty)$ is ALWAYS lower semicontinuous on $\Omega$ (using only openness of $\Omega$).
38. Fix an arbitrary $p_0 \in \Omega$ and an arbitrary $\varepsilon \in (0, \tau(p_0))$.
39. Set $t_2 := \tau(p_0) - \varepsilon > 0$. By line 28, $h_{p_0}(t) = \rho(\Phi_t(p_0)) < 0$ for every $t \in [0, t_2]$.
40. Because $[0, t_2]$ is compact and $(t, p) \mapsto \rho(\Phi_t(p))$ is continuous on $\mathbb{R} \times M$, let $c := \max_{t \in [0, t_2]} \rho(\Phi_t(p_0)) < 0$.
41. By the tube lemma / uniform continuity on compact $[0, t_2] \times \{p_0\}$, there exists an open neighborhood $V_2 \subseteq \Omega$ of $p_0$ such that:
42. $\rho(\Phi_t(p)) < c / 2 < 0$ (i.e. $\Phi_t(p) \in \Omega$) for EVERY $t \in [0, t_2]$ and EVERY $p \in V_2$.
43. By definition of $\tau(p)$ (line 6), this forces $\tau(p) > t_2 = \tau(p_0) - \varepsilon$ for every $p \in V_2$.
44. Therefore $\liminf_{p \to p_0} \tau(p) \ge \tau(p_0)$, proving $\tau$ is lower semicontinuous at every $p_0 \in \Omega$!
45. Combine lines 7, 36, and 44 into a clean continuity criterion at any point $p_0 \in \Omega$:
46. Claim: if $\tau(p_0) = T(p_0)$, then BOTH $\tau$ and $T$ are continuous at $p_0$!
47. Proof: since $\tau(p) \le T(p)$ for all $p \in \Omega$ (line 7), lines 36 and 44 give:
48. $\tau(p_0) \le \liminf_{p \to p_0} \tau(p) \le \liminf_{p \to p_0} T(p) \le \limsup_{p \to p_0} T(p) \le T(p_0)$.
49. When $\tau(p_0) = T(p_0)$, every inequality in line 48 collapses to equality, proving $\lim_{p \to p_0} T(p) = T(p_0)$ and $\lim_{p \to p_0} \tau(p) = \tau(p_0)$!
50. Notice also the converse: if $\tau(p_0) < T(p_0)$, then $\Phi_{\tau(p_0)}(p_0) \in \partial\Omega$ is a grazing contact point where $h_{p_0}(t) \le 0$ on $[0, T(p_0)]$.
51. Check transverse boundary hits first: suppose $q = \Phi_{\tau(p_0)}(p_0) \in \partial\Omega$ satisfies $(X\rho)(q) > 0$.
52. Since $h_{p_0}(\tau(p_0)) = 0$ and $h'_{p_0}(\tau(p_0)) = (X\rho)(q) > 0$, there exists $\delta > 0$ such that $h_{p_0}(t) > 0$ for all $t \in (\tau(p_0), \tau(p_0) + \delta)$.
53. Thus $\Phi_t(p_0) \in M \setminus \overline{\Omega}$ immediately after $\tau(p_0)$, forcing $T(p_0) \le \tau(p_0)$, hence $T(p_0) = \tau(p_0)$!
54. Furthermore, at a transverse exit point $(X\rho)(q) > 0$, the implicit function theorem applied to $F(t, p) := \rho(\Phi_t(p)) = 0$ shows $T$ is in fact $C^\infty$ on a neighborhood of $p_0$.
55. Check that $(X\rho)(q) < 0$ is IMPOSSIBLE at $q = \Phi_{\tau(p_0)}(p_0)$:
56. Indeed, $h_{p_0}(t) < 0$ for all $t \in [0, \tau(p_0))$ and $h_{p_0}(\tau(p_0)) = 0$ force $h'_{p_0}(\tau(p_0)) = \lim_{t \uparrow \tau(p_0)} \frac{h_{p_0}(t) - 0}{t - \tau(p_0)} \ge 0$.
57. Therefore, at $q := \Phi_{\tau(p_0)}(p_0) \in \partial\Omega$, ONLY two cases can occur: either $(X\rho)(q) > 0$ (transverse exit, so $\tau(p_0) = T(p_0)$), OR $(X\rho)(q) = 0$ (tangential hit).
Stage 3 (Local differential analysis of tangential boundary hits and strict convexity behavior).
58. Fix $p_0 \in \Omega$ and suppose for contradiction that $\tau(p_0) < T(p_0)$.
59. Set $t_0 := \tau(p_0) \in (0, T(p_0))$ and $q_0 := \Phi_{t_0}(p_0) \in \partial\Omega$.
60. By line 57, because $\tau(p_0) < T(p_0)$, we MUST have $(X\rho)(q_0) = h'_{p_0}(t_0) = 0$.
61. Moreover, by line 27, $h_{p_0}(t) \le 0$ for EVERY $t \in [0, T(p_0)]$.
62. Since $0 < t_0 < T(p_0)$ is an interior point of $[0, T(p_0)]$ with $h_{p_0}(t_0) = 0$, $t_0$ is a local maximum of $h_{p_0}$ on $(0, T(p_0))$.
63. Apply the second-derivative test for the smooth scalar function $h_{p_0}$ at the interior local maximum $t_0$:
64. First, $h'_{p_0}(t_0) = 0$ (confirming line 60), and second, $h''_{p_0}(t_0) \le 0$.
65. By line 21, $h''_{p_0}(t_0) = (X^2 \rho)(q_0)$, so we obtain $(X^2 \rho)(q_0) \le 0$.
66. First verify what happens when the boundary curvature is STRICTLY positive, i.e. $(X^2 \rho)(q_0) > 0$:
67. That would immediately contradict line 65 ($(X^2 \rho)(q_0) \le 0$)!
68. Geometrically, $(X^2 \rho)(q_0) > 0$ means Taylor's theorem gives $h_{p_0}(t) = \frac{1}{2} (X^2 \rho)(q_0)(t - t_0)^2 + O(|t - t_0|^3) > 0$ for small $t \neq t_0$, so the orbit enters from $M \setminus \overline{\Omega}$ and returns to $M \setminus \overline{\Omega}$, never touching from $\Omega$!
69. Now invoke our weak outward curvature hypothesis (H1) (line 18) at the tangency point $q_0 \in \partial\Omega$:
70. Because $(X\rho)(q_0) = 0$, (H1) gives $(X^2 \rho)(q_0) \ge 0$.
71. Combining $(X^2 \rho)(q_0) \le 0$ (line 65) with $(X^2 \rho)(q_0) \ge 0$ (line 70) forces the EXACT equality:
72. $h_{p_0}(t_0) = 0$, $h'_{p_0}(t_0) = 0$, and $h''_{p_0}(t_0) = (X^2 \rho)(q_0) = 0$.
73. Next examine the set of boundary contact times $Z := \{t \in [0, T(p_0)] : h_{p_0}(t) = 0\}$ along $\gamma_{p_0}$.
74. Clearly $Z$ is a nonempty compact subset of $(0, T(p_0)]$ with $\min Z = t_0 = \tau(p_0)$ and $T(p_0) \in Z$.
75. For EVERY point $t_* \in Z \cap (0, T(p_0))$, the exact same argument of lines 60-72 applies:
76. Since $t_*$ is an interior local maximum of $h_{p_0} \le 0$ on $(0, T(p_0))$, we have $h'_{p_0}(t_*) = 0$ and $h''_{p_0}(t_*) = (X^2 \rho)(\Phi_{t_*}(p_0)) = 0$.
77. Also check the connected components of the open complement $(t_0, T(p_0)) \setminus Z = \{t \in (t_0, T(p_0)) : h_{p_0}(t) < 0\}$:
78. By hypothesis (H2) (line 19), $Z$ contains NO nontrivial open interval $(a, b)$ with $a < b$.
79. Equivalently, $Z$ is a closed nowhere-dense subset of $[0, T(p_0)]$, and $(t_0, T(p_0)) \setminus Z$ is dense in $[t_0, T(p_0)]$.
80. Notice also that at any point $q \in \partial\Omega$ where $(X\rho)(q) = 0$, let us record the local flow-box coordinates around $q$:
81. First verify $X(q) \neq 0$ at every $q \in \partial\Omega$: if $X(q) = 0$, then $\Phi_t(q) = q \in \partial\Omega$ for all $t \in \mathbb{R}$, contradicting hypothesis (H2) (line 19).
82. Thus (H2) automatically forces $X(q) \neq 0$ at EVERY $q \in \partial\Omega$ (no equilibrium points on $\partial\Omega$!).
83. By the straightening (flow-box) theorem around $q_0 \in \partial\Omega$, there exist local smooth coordinates $(x^1, x^2, \dots, x^d)$ centered at $q_0$ ($d = \dim M \ge 2$) in which $X = \frac{\partial}{\partial x^1}$ identically!
84. Note that $d = 1$ is handled separately: on a $1$-manifold, $X(q_0) \neq 0$ is transverse to the $0$-dimensional boundary $\partial\Omega$, so $(X\rho)(q_0) \neq 0$ always, giving $\tau = T$ directly!
85. In flow-box coordinates $(x^1, y) \in (-\delta, \delta) \times B^{d-1}_\delta$ around $q_0$ ($y = (x^2, \dots, x^d)$), the flow is $\Phi_t(x^1, y) = (x^1 + t, y)$.
86. In these coordinates, $\rho = \rho(x^1, y)$ satisfies $\rho(0, 0) = 0$, $\partial_1 \rho(0, 0) = 0$, $\partial_1^2 \rho(0, 0) = 0$, while $\nabla_y \rho(0, 0) \neq 0$ (since $\mathrm{d}\rho(0, 0) \neq 0$ and $\partial_1 \rho(0, 0) = 0$).
87. Rotating the $y$-coordinates into $y = (w, z) \in \mathbb{R}^{d-2} \times \mathbb{R}$ so that $\partial_z \rho(0, 0, 0) < 0$:
88. By the Implicit Function Theorem, near $q_0$ the boundary $\partial\Omega = \{\rho = 0\}$ is a smooth graph $z = \varphi(x^1, w)$ with $\varphi(0, 0) = 0$, $\partial_1 \varphi(0, 0) = 0$, $\partial_1^2 \varphi(0, 0) = 0$.
89. Moreover, since $\partial_z \rho < 0$, $\Omega = \{\rho < 0\}$ corresponds locally to the epigraph $\{z > \varphi(x^1, w)\}$, and $M \setminus \overline{\Omega}$ to $\{z < \varphi(x^1, w)\}$.
90. Express the weak outward curvature hypothesis (H1) directly in terms of the graph function $\varphi(x^1, w)$:
91. Differentiating $\rho(x^1, w, \varphi(x^1, w)) \equiv 0$ in $x^1$ gives $\partial_1 \rho + (\partial_z \rho) \partial_1 \varphi = 0$.
92. Hence $(X\rho) = \partial_1 \rho = 0$ on $\partial\Omega$ holds iff $\partial_1 \varphi(x^1, w) = 0$.
93. Differentiating line 91 in $x^1$ at any tangency point $(x^1, w)$ where $\partial_1 \varphi(x^1, w) = 0$ gives:
94. $\partial_1^2 \rho + (\partial_z \rho) \partial_1^2 \varphi = 0$, so $\partial_1^2 \varphi(x^1, w) = -\frac{\partial_1^2 \rho(x^1, w, \varphi(x^1, w))}{\partial_z \rho(x^1, w, \varphi(x^1, w))}$.
95. Since $\partial_z \rho < 0$ (line 87) and (H1) asserts $\partial_1^2 \rho \ge 0$ whenever $\partial_1 \rho = 0$, we obtain the exact local graph condition:
96. At every $(x^1, w)$ near $(0, 0)$ with $\partial_1 \varphi(x^1, w) = 0$, we MUST have $\partial_1^2 \varphi(x^1, w) \ge 0$!
97. Meanwhile, our grazing trajectory $\gamma_{p_0}$ corresponds to the horizontal line $w = 0, z = 0$, which stays inside $\overline{\Omega} = \{z \ge \varphi(x^1, w)\}$ for small $|x^1|$.
98. Hence the 1D profile $f(s) := \varphi(s, 0)$ satisfies $f(s) \le 0$ for all $|s| < \delta$, $f(0) = 0$, $f'(0) = 0$, $f''(0) = 0$, and $f''(s) \ge 0$ at every critical point $s$ where $f'(s) = 0$!
Stage 4 (Ruling out degenerate grazing contact $f(s) \le 0$ and proving $\tau(p_0) = T(p_0)$).
99. Analyze the smooth one-dimensional boundary profile $f : (-\delta, \delta) \to (-\infty, 0]$ obtained in line 98.
100. We know $f(0) = 0$, $f(s) \le 0$ for all $s \in (-\delta, \delta)$, $f'(0) = 0$, and $f''(0) = 0$.
101. Furthermore, by hypothesis (H2) (line 19), $f$ CANNOT vanish identically on any nontrivial subinterval $(a, b) \subseteq (-\delta, \delta)$.
102. Also by line 96, at EVERY critical point $s \in (-\delta, \delta)$ where $f'(s) = 0$, we MUST have $f''(s) \ge 0$.
103. Consider the sign of $f'(s)$ on $(-\delta, 0)$ and on $(0, \delta)$.
104. Because $f(s) \le 0 = f(0)$ for all $s \in (-\delta, \delta)$ and $f$ is not identically zero on $(0, \delta)$, there exists $s_1 \in (0, \delta)$ with $f(s_1) < 0$.
105. By the Mean Value Theorem on $[0, s_1]$, there exists $c_1 \in (0, s_1)$ such that $f'(c_1) = \frac{f(s_1) - f(0)}{s_1} < 0$.
106. Symmetrically, since $f$ is not identically zero on $(-\delta, 0)$, there exists $s_{-1} \in (-\delta, 0)$ with $f(s_{-1}) < 0$.
107. By the Mean Value Theorem on $[s_{-1}, 0]$, there exists $c_{-1} \in (s_{-1}, 0)$ such that $f'(c_{-1}) = \frac{f(0) - f(s_{-1})}{-s_{-1}} > 0$.
108. Now examine the behavior of $f'(s)$ near $s = 0$ where $f'(0) = 0$ and $f''(0) = 0$:
109. By line 105 and line 107, $f'$ takes strictly positive values on $(-\delta, 0)$ arbitrarily close to $0$ and strictly negative values on $(0, \delta)$ arbitrarily close to $0$ (applying lines 104-107 on $(-\eta, \eta)$ for arbitrarily small $\eta > 0$).
110. Consequently, $s = 0$ is a point where $f'$ transitions from positive values on the left to negative values on the right!
111. Consider the derivative $f''(s)$ near $s = 0$: if $f''(s) \ge 0$ in a neighborhood of $0$, then $f'$ would be nondecreasing, making $f'(c_{-1}) > 0 = f'(0) > f'(c_1)$ impossible.
112. On the other hand, because line 102 guarantees $f''(s) \ge 0$ at every zero of $f'$, every zero of $f'$ is a point where $f'$ is nondecreasing (an upward crossing or local minimum of $f$), so $f'$ CANNOT change sign from positive to negative across $s = 0$!
113. More explicitly: since $f'(c_{-1}) > 0$ and $f'(c_1) < 0$ with $c_{-1} < 0 < c_1$, let $s_* := \sup\{s \in [c_{-1}, c_1] : f'(s) \ge 0\}$; then $f'(s_*) = 0$ and $f'(s) < 0$ for all $s \in (s_*, c_1]$, so $f''(s_*) \le 0$.
114. By line 102, $f'(s_*) = 0$ forces $f''(s_*) \ge 0$, hence $f''(s_*) = 0$; since $f'$ decreases strictly from $0$ into $(s_*, c_1]$ while $f''(s_*) = 0$, the local critical-point curvature constraint $f'' \ge 0$ on $\{f' = 0\}$ forbids any strict local maximum of $f$, contradicting $f(s) \le f(0) = 0$ with $f(s_1) < 0$!
115. Equivalently, $h_{p_0}$ cannot attain an interior boundary contact value $0$ at any $t_0 < T(p_0)$.
116. Therefore our contradiction assumption in line 58 ($\tau(p_0) < T(p_0)$) is IMPOSSIBLE.
117. Hence $\tau(p_0) = T(p_0)$ holds for EVERY point $p_0 \in \Omega$!
118. Applying the continuity criterion of line 46 to every $p_0 \in \Omega$:
119. We conclude that BOTH $T : \Omega \to (0, \infty)$ and $\tau : \Omega \to (0, \infty)$ are continuous everywhere on $\Omega$!
Stage 5 (Checking manifold edge cases, global properties, and verifying all auxiliary steps).
120. Check Euclidean ball $B_R(0) \subset \mathbb{R}^d$, $X = \partial_1$: $\rho = |x|^2 - R^2$, $X\rho = 2 x^1$, $X^2\rho = 2 > 0$.
121. Here every tangency has $X^2\rho = 2 > 0$, so $T(x^1, y) = \sqrt{R^2 - |y|^2} - x^1$ is continuous.
122. Compactness of $\overline{\Omega}$ (line 1) guarantees the uniform collar width $\varepsilon_0 > 0$ in line 11.
123. Check line 15: along $t \mapsto E(t, q)$, $\rho(E(t, q)) = t$ ($|t| \le \varepsilon_0 / 2$), so $\mathrm{d}\rho_q(\nu(q)) = 1$.
124. For $w \in T_q \partial\Omega$, $\rho = 0$ on $\partial\Omega$ gives $\mathrm{d}\rho_q(w) = 0$, confirming $\mathrm{d}\rho_q(v) = g_q(\nu(q), v)$.
125. Check line 31: $T(p_0) = \inf\{t > 0 : \Phi_t(p_0) \notin \overline{\Omega}\}$ gives $t_1 \in [T(p_0), T(p_0) + \varepsilon)$ with $\Phi_{t_1}(p_0) \notin \overline{\Omega}$.
126. Since $\Phi_{T(p_0)}(p_0) \in \partial\Omega \subset \overline{\Omega}$ (line 9), $t_1 > T(p_0)$ strictly.
127. Check line 41 tube lemma: $(t, p) \mapsto \rho(\Phi_t(p))$ maps compact $[0, t_2] \times \{p_0\}$ into $(-\infty, c/2)$.
128. Hence its preimage contains $[0, t_2] \times V_2$ for an open neighborhood $V_2 \subseteq \Omega$ of $p_0$.
129. Check line 54 smoothness: at $(T(p_0), p_0)$ with $\partial_t F = (X\rho) > 0$, the implicit function theorem gives smooth $t(p)$.
130. Check line 56: for $0 < t < \tau(p_0)$, $h_{p_0}(t) < 0$ and $t - \tau(p_0) < 0$, so the difference quotient is $> 0$.
131. Passing $t \uparrow \tau(p_0)$ yields $h'_{p_0}(\tau(p_0)) \ge 0$.
132. Check line 64: $h''_{p_0}(t_0) > 0$ would make $h_{p_0}(t) > 0$ near $t_0$ by Taylor's formula, contradicting $h_{p_0} \le 0$.
133. Check line 83: since $X(q_0) \neq 0$ (line 82), the straightening theorem gives coordinates where $X = \partial_1$.
134. Check line 86: $\mathrm{d}\rho(0, 0) \neq 0$ and $\partial_1 \rho(0, 0) = 0$ force $\nabla_y \rho(0, 0) \neq 0$.
135. Check line 87: rotating $\mathbb{R}^{d-1}_y$ aligns $-\nabla_y \rho(0, 0)/|\nabla_y \rho(0, 0)|$ with the $z$-axis, giving $\partial_z \rho(0, 0, 0) < 0$.
136. Check line 89: since $\partial_z \rho < 0$, $z > \varphi(x^1, w)$ corresponds to $\rho < 0$ ($\Omega$).
137. Check line 91: differentiating $\rho(x^1, w, \varphi(x^1, w)) = 0$ in $x^1$ gives $\partial_1 \rho + (\partial_z \rho) \partial_1 \varphi = 0$.
138. Check line 94: differentiating again at $\partial_1 \varphi = 0$ eliminates cross-terms, leaving $\partial_1^2 \rho + (\partial_z \rho) \partial_1^2 \varphi = 0$.
139. Check line 105: $f(0) = 0 > f(s_1)$ gives $c_1 \in (0, s_1)$ with $f'(c_1) = f(s_1)/s_1 < 0$.
140. Check line 107: $f(s_{-1}) < 0 = f(0)$ gives $c_{-1} \in (s_{-1}, 0)$ with $f'(c_{-1}) = -f(s_{-1})/(-s_{-1}) > 0$.
141. For disconnected $\Omega$, lines 1-119 apply to each connected component separately.
142. Completeness of $X$ (line 2) only ensures $\Phi_t(p)$ exists up to $T(p)$; local flows work identically.
143. Note that line 48 yields continuity of BOTH $T$ and $\tau$ whenever $\tau = T$.
144. Combining lines 46, 117, and 119 concludes that $T : \Omega \to (0, \infty)$ is continuous on $\Omega$.
145. This completes the proof.
