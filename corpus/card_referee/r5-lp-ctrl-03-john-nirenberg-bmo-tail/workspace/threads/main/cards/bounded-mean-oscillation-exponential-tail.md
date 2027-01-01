+++
title = "Exponential distribution tail bound for functions of bounded mean oscillation on cubes"
kind = "claim"
+++

## Statement

Let $f \in L^1_{\mathrm{loc}}(\mathbb{R}^n)$ ($n \ge 1$) have finite bounded mean oscillation seminorm $\|f\|_* := \sup_Q \frac{1}{|Q|} \int_Q |f(x) - f_Q|\,\mathrm{d}x < \infty$ (supremum over all bounded axes-parallel cubes $Q \subset \mathbb{R}^n$, where $f_Q := \frac{1}{|Q|} \int_Q f(x)\,\mathrm{d}x$). Then for every axes-parallel cube $Q_0 \subset \mathbb{R}^n$ and every $\lambda > 0$, $|\{x \in Q_0 : |f(x) - f_{Q_0}| > \lambda\}| \le e |Q_0| \exp\!\left(-\frac{\lambda}{2^n e \|f\|_*}\right)$ (with the right-hand side interpreted as $0$ when $\|f\|_* = 0$).

## Proof

Stage 1 (Normalization, cube conventions, and the dyadic stopping-time decomposition lemma).
1. Let $f \in L^1_{\mathrm{loc}}(\mathbb{R}^n)$ ($n \ge 1$) have finite bounded mean oscillation seminorm:
2. $\|f\|_* := \sup_Q \frac{1}{|Q|} \int_Q |f(x) - f_Q|\,\mathrm{d}x < \infty$, where $f_Q := \frac{1}{|Q|} \int_Q f(x)\,\mathrm{d}x$ and $Q$ ranges over all bounded half-open axes-parallel cubes $Q = \prod_{j=1}^n [a_j, a_j + \ell)$ ($\ell > 0$).
3. Fix an arbitrary axes-parallel cube $Q_0 \subset \mathbb{R}^n$ of side length $\ell_0 > 0$ (whose boundary has Lebesgue measure $0$, so open, closed, or half-open cubes give identical integrals and measures).
4. Handle the degenerate case $\|f\|_* = 0$ first: then $\int_{Q_0} |f(x) - f_{Q_0}|\,\mathrm{d}x = 0$, so $f(x) = f_{Q_0}$ for a.e. $x \in Q_0$.
5. Consequently, for every $\lambda > 0$, $|\{x \in Q_0 : |f(x) - f_{Q_0}| > \lambda\}| = 0$, satisfying the theorem trivially.
6. Assume henceforth $\|f\|_* > 0$. Define the normalized function $g(x) := \frac{f(x) - f_{Q_0}}{\|f\|_*}$.
7. Observe that $g_Q = \frac{f_Q - f_{Q_0}}{\|f\|_*}$ for every cube $Q$, so $g(x) - g_Q = \frac{f(x) - f_Q}{\|f\|_*}$.
8. Therefore $\|g\|_* = 1$ and $g_{Q_0} = 0$, and for every $\lambda > 0$, $|f(x) - f_{Q_0}| > \lambda \iff |g(x) - g_{Q_0}| > \lambda / \|f\|_*$.
9. Replacing $f$ by $g$ and $\lambda$ by $\lambda / \|f\|_*$, it suffices to prove for $\|g\|_* = 1$ and $g_{Q_0} = 0$ that for all $\lambda > 0$:
10. $|\{x \in Q_0 : |g(x)| > \lambda\}| \le e |Q_0| \exp\!\left(-\frac{\lambda}{2^n e}\right)$.
11. For any half-open cube $Q = \prod_{j=1}^n [a_j, a_j + \ell)$, define its *dyadic descendants* $\mathcal{D}(Q) := \bigcup_{m=0}^\infty \mathcal{D}_m(Q)$:
12. $\mathcal{D}_0(Q) := \{Q\}$, and $\mathcal{D}_{m+1}(Q)$ is obtained by bisecting every cube in $\mathcal{D}_m(Q)$ along each of the $n$ coordinate axes into $2^n$ congruent half-open subcubes of side length $2^{-(m+1)} \ell$.
13. Note the exact dyadic nesting property: any two cubes $R, S \in \mathcal{D}(Q)$ are either disjoint ($R \cap S = \emptyset$) or nested ($R \subseteq S$ or $S \subseteq R$).
14. Every proper dyadic subcube $R \in \mathcal{D}_m(Q)$ ($m \ge 1$) has a unique dyadic parent $\widehat{R} \in \mathcal{D}_{m-1}(Q)$ with $R \subset \widehat{R}$ and $|\widehat{R}| = 2^n |R|$.
15. Also recall the dyadic Lebesgue differentiation property for $h \in L^1(Q)$:
16. For a.e. $x \in Q$, letting $R_m(x) \in \mathcal{D}_m(Q)$ be the unique generation-$m$ dyadic cube containing $x$, we have $\lim_{m \to \infty} \frac{1}{|R_m(x)|} \int_{R_m(x)} h(y)\,\mathrm{d}y = h(x)$.
17. Indeed, for any continuous $\varphi \in C(\overline{Q})$ this holds everywhere in $Q$ by uniform continuity, and density of $C(\overline{Q})$ in $L^1(Q)$ together with the weak-type $(1, 1)$ dyadic maximal inequality establishes it for all $h \in L^1(Q)$.
18. Verify the dyadic maximal weak-$(1, 1)$ inequality inline for any $h \in L^1(Q)$ and $t > 0$:
19. Set $E_t := \{x \in Q : M_Q^{\mathrm{dy}} h(x) := \sup_{m \ge 0} \frac{1}{|R_m(x)|} \int_{R_m(x)} |h| > t\}$.
20. Every $x \in E_t$ lies in a maximal cube $R \in \mathcal{D}(Q)$ with $\frac{1}{|R|} \int_R |h| > t$ (since generation $m \ge 0$ is bounded below by $0$, a smallest $m$ exists!).
21. By line 13, distinct maximal cubes $\{R_j\}$ are pairwise disjoint, so $|E_t| = \sum_j |R_j| \le \frac{1}{t} \sum_j \int_{R_j} |h| \le \frac{1}{t} \int_Q |h|$.
22. Applying standard density ($\|h - \varphi\|_{L^1(Q)} < \varepsilon \delta$) to line 21 proves line 16 completely inline!
Stage 2 (Single-step dyadic stopping-time selection at height $\alpha := e > 1$).
23. Fix the height constant $\alpha := e > 1$ (note $e > 1$ strictly).
24. Lemma (Single-Step Decomposition): let $Q \subseteq Q_0$ be ANY dyadic subcube of $Q_0$ (so $\frac{1}{|Q|} \int_Q |g - g_Q| \le \|g\|_* = 1 < \alpha$).
25. Define the collection $\mathcal{B}(Q)$ of all dyadic subcubes $R \in \mathcal{D}(Q)$ satisfying $\frac{1}{|R|} \int_R |g(x) - g_Q|\,\mathrm{d}x > \alpha$.
26. Notice that $Q \notin \mathcal{B}(Q)$ because $\frac{1}{|Q|} \int_Q |g - g_Q| \le 1 < e = \alpha$.
27. Let $\mathcal{S}(Q) = \{R_j\}_{j \in J}$ be the (at most countable, possibly empty) family of MAXIMAL cubes in $\mathcal{B}(Q)$ under inclusion.
28. Verify existence of a maximal ancestor for every $R \in \mathcal{B}(Q)$: $R \in \mathcal{D}_m(Q)$ has only $m$ ancestors in $\mathcal{D}(Q)$, so the smallest-generation ancestor in $\mathcal{B}(Q)$ is maximal.
29. Property (P1) (Pairwise disjointness): by line 13 and maximality, distinct cubes in $\mathcal{S}(Q)$ are pairwise disjoint.
30. Property (P2) (Measure decay): summing $|R_j| < \alpha^{-1} \int_{R_j} |g - g_Q|$ over disjoint $R_j \in \mathcal{S}(Q)$ gives:
31. $\sum_{R \in \mathcal{S}(Q)} |R| \le \frac{1}{\alpha} \sum_{R \in \mathcal{S}(Q)} \int_R |g - g_Q|\,\mathrm{d}x \le \frac{1}{\alpha} \int_Q |g - g_Q|\,\mathrm{d}x \le \frac{1}{\alpha} |Q| = e^{-1} |Q|$.
32. Property (P3) (Bounded average jump): for every $R \in \mathcal{S}(Q)$, since $Q \notin \mathcal{B}(Q)$ (line 26), $R$ is a PROPER subcube of $Q$.
33. Therefore its dyadic parent $\widehat{R} \in \mathcal{D}(Q)$ satisfies $\widehat{R} \notin \mathcal{B}(Q)$ (by maximality of $R$ in $\mathcal{B}(Q)$!).
34. Equivalently, $\frac{1}{|\widehat{R}|} \int_{\widehat{R}} |g - g_Q|\,\mathrm{d}x \le \alpha = e$.
35. Since $R \subset \widehat{R}$ and $|\widehat{R}| = 2^n |R|$ (line 14), we compute:
36. $|g_R - g_Q| = \left|\frac{1}{|R|} \int_R (g - g_Q)\,\mathrm{d}x\right| \le \frac{1}{|R|} \int_R |g - g_Q|\,\mathrm{d}x \le \frac{2^n}{|\widehat{R}|} \int_{\widehat{R}} |g - g_Q|\,\mathrm{d}x \le 2^n \alpha = 2^n e$.
37. Property (P4) (Pointwise bound outside $\bigcup \mathcal{S}(Q)$): let $x \in Q \setminus \bigcup_{R \in \mathcal{S}(Q)} R$.
38. Then NO dyadic subcube $R_m(x) \in \mathcal{D}_m(Q)$ ($m \ge 0$) belongs to $\mathcal{B}(Q)$ (otherwise its maximal ancestor would belong to $\mathcal{S}(Q)$ and contain $x$!).
39. Thus $\frac{1}{|R_m(x)|} \int_{R_m(x)} |g(y) - g_Q|\,\mathrm{d}y \le \alpha = e$ for EVERY $m \ge 0$.
40. Applying dyadic Lebesgue differentiation (line 16) to $h := |g - g_Q| \in L^1(Q)$ yields:
41. $|g(x) - g_Q| = \lim_{m \to \infty} \frac{1}{|R_m(x)|} \int_{R_m(x)} |g(y) - g_Q|\,\mathrm{d}y \le \alpha = e$ for a.e. $x \in Q \setminus \bigcup_{R \in \mathcal{S}(Q)} R$!
42. Since $n \ge 1$, $e < 2^n e$, so in particular $|g(x) - g_Q| \le 2^n e$ for a.e. $x \in Q \setminus \bigcup_{R \in \mathcal{S}(Q)} R$.
Stage 3 (Recursive stopping-time tree $\{\mathcal{F}_k\}_{k \ge 0}$ and inductive bounds).
43. Construct nested generations $\mathcal{F}_0, \mathcal{F}_1, \mathcal{F}_2, \dots$ of pairwise disjoint dyadic subcubes of $Q_0$ inductively:
44. Generation $0$: set $\mathcal{F}_0 := \{Q_0\}$ (a single cube, with $g_{Q_0} = 0$).
45. Inductive step ($k \to k + 1$): given a countable family $\mathcal{F}_k$ of pairwise disjoint dyadic subcubes of $Q_0$, apply the Single-Step Decomposition (lines 24-42) to EACH $Q \in \mathcal{F}_k$ independently.
46. Define $\mathcal{F}_{k+1} := \bigcup_{Q \in \mathcal{F}_k} \mathcal{S}(Q)$.
47. Verify that every cube $Q \in \mathcal{F}_k$ satisfies the hypothesis of line 24: since $\|g\|_* = 1$, $\frac{1}{|Q|} \int_Q |g - g_Q| \le 1 < e$ holds for EVERY cube $Q \in \mathcal{F}_k$!
48. Set $U_k := \bigcup_{Q \in \mathcal{F}_k} Q \subseteq Q_0$ for each $k \ge 0$ (so $U_0 = Q_0$).
49. Prove four properties of $\{\mathcal{F}_k\}_{k \ge 0}$ simultaneously by induction on $k \ge 0$:
50. (I1) $\mathcal{F}_k$ is a countable family of pairwise disjoint dyadic subcubes of $Q_0$.
51. (I2) $|U_k| = \sum_{Q \in \mathcal{F}_k} |Q| \le e^{-k} |Q_0|$ (and $U_k \subseteq U_{k-1}$ for all $k \ge 1$).
52. (I3) For every $Q \in \mathcal{F}_k$, $|g_Q| \le k \cdot 2^n e$.
53. (I4) For a.e. $x \in Q_0 \setminus U_k$, $|g(x)| \le k \cdot 2^n e$.
54. Check base case $k = 0$: $\mathcal{F}_0 = \{Q_0\}$ is pairwise disjoint; $|U_0| = |Q_0| = e^0 |Q_0|$; $|g_{Q_0}| = 0 = 0 \cdot 2^n e$; and $Q_0 \setminus U_0 = \emptyset$, so (I4) holds vacuously.
55. Inductive step: assume (I1)-(I4) hold for generation $k \ge 0$, and verify them for generation $k + 1$.
56. Proof of (I1) for $k + 1$: each $\mathcal{S}(Q)$ ($Q \in \mathcal{F}_k$) consists of pairwise disjoint dyadic subcubes of $Q$ (P1), and distinct $Q, Q' \in \mathcal{F}_k$ are disjoint by (I1) at $k$; hence $\mathcal{F}_{k+1}$ is pairwise disjoint and countable.
57. Proof of (I2) for $k + 1$: each $R \in \mathcal{S}(Q)$ lies inside $Q \subseteq U_k$, so $U_{k+1} \subseteq U_k$.
58. Summing (P2) (line 31) over all $Q \in \mathcal{F}_k$ yields:
59. $|U_{k+1}| = \sum_{Q \in \mathcal{F}_k} \sum_{R \in \mathcal{S}(Q)} |R| \le \sum_{Q \in \mathcal{F}_k} e^{-1} |Q| = e^{-1} |U_k| \le e^{-(k+1)} |Q_0|$.
60. Proof of (I3) for $k + 1$: let $R \in \mathcal{F}_{k+1}$; by line 46, $R \in \mathcal{S}(Q)$ for a unique $Q \in \mathcal{F}_k$.
61. By the triangle inequality, (P3) (line 36), and (I3) at generation $k$:
62. $|g_R| \le |g_R - g_Q| + |g_Q| \le 2^n e + k \cdot 2^n e = (k + 1) \cdot 2^n e$.
63. Proof of (I4) for $k + 1$: decompose $Q_0 \setminus U_{k+1} = (Q_0 \setminus U_k) \sqcup (U_k \setminus U_{k+1})$.
64. On $Q_0 \setminus U_k$, (I4) at generation $k$ gives $|g(x)| \le k \cdot 2^n e \le (k + 1) \cdot 2^n e$ a.e.
65. On $U_k \setminus U_{k+1} = \bigsqcup_{Q \in \mathcal{F}_k} \left(Q \setminus \bigcup_{R \in \mathcal{S}(Q)} R\right)$:
66. Fix $Q \in \mathcal{F}_k$; by (P4) (line 41-42), for a.e. $x \in Q \setminus \bigcup_{R \in \mathcal{S}(Q)} R$, we have $|g(x) - g_Q| \le e \le 2^n e$.
67. Combining with (I3) at generation $k$ ($|g_Q| \le k \cdot 2^n e$) via the triangle inequality gives:
68. $|g(x)| \le |g(x) - g_Q| + |g_Q| \le 2^n e + k \cdot 2^n e = (k + 1) \cdot 2^n e$ for a.e. $x \in Q \setminus \bigcup_{R \in \mathcal{S}(Q)} R$.
69. Since $\mathcal{F}_k$ is countable (I1), the countable union of null exceptions across $Q \in \mathcal{F}_k$ has Lebesgue measure $0$.
70. Therefore $|g(x)| \le (k + 1) \cdot 2^n e$ for a.e. $x \in Q_0 \setminus U_{k+1}$, closing the induction for (I1)-(I4)!
Stage 4 (Converting the discrete-level decay $|U_k| \le e^{-k} |Q_0|$ to the continuous exponential tail for all $\lambda > 0$).
71. Fix an arbitrary real number $\lambda > 0$, and let $E(\lambda) := \{x \in Q_0 : |g(x)| > \lambda\}$.
72. Set the unique nonnegative integer $k := \left\lfloor \frac{\lambda}{2^n e} \right\rfloor \ge 0$.
73. By definition of floor, $k \cdot 2^n e \le \lambda < (k + 1) \cdot 2^n e$.
74. Equivalently, dividing by $2^n e > 0$ gives $k \le \frac{\lambda}{2^n e} < k + 1$, so $-(k + 1) < -\frac{\lambda}{2^n e}$.
75. Therefore $e^{-k} = e \cdot e^{-(k + 1)} < e \cdot \exp\!\left(-\frac{\lambda}{2^n e}\right)$!
76. Case 1 ($k = 0$, i.e. $0 < \lambda < 2^n e$):
77. Trivially $E(\lambda) \subseteq Q_0$, so $|E(\lambda)| \le |Q_0| = e^0 |Q_0| < e |Q_0| \exp\!\left(-\frac{\lambda}{2^n e}\right)$ by line 75.
78. Case 2 ($k \ge 1$, i.e. $\lambda \ge 2^n e$):
79. For every $x \in E(\lambda)$, we have $|g(x)| > \lambda \ge k \cdot 2^n e$ (line 73).
80. By (I4) (line 53), the set $N_k := \{x \in Q_0 \setminus U_k : |g(x)| > k \cdot 2^n e\}$ has Lebesgue measure $0$.
81. Since $E(\lambda) \subseteq U_k \cup N_k$, monotonicity and subadditivity of Lebesgue measure give:
82. $|E(\lambda)| \le |U_k| + |N_k| = |U_k|$.
83. By (I2) (line 51), $|U_k| \le e^{-k} |Q_0|$.
84. Applying line 75 yields $|E(\lambda)| \le e^{-k} |Q_0| < e |Q_0| \exp\!\left(-\frac{\lambda}{2^n e}\right)$!
85. Combining Case 1 (line 77) and Case 2 (line 84) establishes line 10 for EVERY $\lambda > 0$.
86. Undo the normalization of lines 6-9 ($g = (f - f_{Q_0}) / \|f\|_*$ and $\lambda \mapsto \lambda / \|f\|_*$):
87. $|\{x \in Q_0 : |f(x) - f_{Q_0}| > \lambda\}| \le e |Q_0| \exp\!\left(-\frac{\lambda}{2^n e \|f\|_*}\right)$ for every cube $Q_0$ and every $\lambda > 0$!
Stage 5 (Checking $L^p$ integrability corollaries, sharpness on $\ln|x|$, and verifying every auxiliary step).
88. Verify the immediate $L^p$ oscillation corollary for every $1 \le p < \infty$ via layer-cake integration:
89. $\frac{1}{|Q_0|} \int_{Q_0} |f(x) - f_{Q_0}|^p\,\mathrm{d}x = \frac{1}{|Q_0|} \int_0^\infty p \lambda^{p-1} |\{x \in Q_0 : |f(x) - f_{Q_0}| > \lambda\}|\,\mathrm{d}\lambda$.
90. Substituting line 87 yields $\le e \int_0^\infty p \lambda^{p-1} e^{-\lambda / (2^n e \|f\|_*)} \,\mathrm{d}\lambda = e \Gamma(p + 1) (2^n e \|f\|_*)^p < \infty$.
91. Thus every function with $\|f\|_* < \infty$ automatically lies in $L^p_{\mathrm{loc}}(\mathbb{R}^n)$ for ALL $1 \le p < \infty$ (and even $\exp(c |f - f_{Q_0}| / \|f\|_*) \in L^1(Q_0)$ for every $0 < c < (2^n e)^{-1}$!).
92. Check sharpness of the exponential decay rate on $f(x) := \ln |x|$ in dimension $n = 1$ on $Q_0 = (0, 1)$:
93. Here $f_{Q_0} = \int_0^1 \ln x\,\mathrm{d}x = -1$, so $|\{x \in (0, 1) : |\ln x + 1| > \lambda\}| = e^{-(\lambda + 1)}$ for $\lambda > 1$, exhibiting genuine exponential (not faster) tail decay.
94. Check translation and dilation invariance of line 87:
95. Setting $\tilde{f}(x) := f(a x + b)$ ($a > 0, b \in \mathbb{R}^n$) preserves $\|\tilde{f}\|_* = \|f\|_*$ and scales both $|E(\lambda)|$ and $|Q_0|$ by $a^{-n}$, leaving line 87 invariant.
96. Check scaling in $f$: replacing $f$ by $c f$ ($c > 0$) scales both $\lambda$ and $\|f\|_*$ by $c$, leaving the exponent $-\lambda / (2^n e \|f\|_*)$ invariant.
97. Check adding a constant $f \mapsto f + C$: both $f - f_{Q_0}$ and $\|f\|_*$ are completely invariant.
98. Verify line 17-22 (dyadic Lebesgue differentiation) completely rigorously:
99. Fix $h \in L^1(Q)$ and $\eta > 0$; let $\Lambda(x) := \limsup_{m \to \infty} \left|\frac{1}{|R_m(x)|} \int_{R_m(x)} h - h(x)\right|$.
100. For any $\varepsilon > 0$, choose continuous $\varphi \in C(\overline{Q})$ such that $\int_Q |h - \varphi| < \varepsilon$ (density of $C(\overline{Q})$ in $L^1(Q)$).
101. Since $\varphi$ is uniformly continuous on compact $\overline{Q}$ and $\operatorname{diam}(R_m(x)) = 2^{-m} \sqrt{n} \ell \to 0$, $\lim_{m \to \infty} \frac{1}{|R_m(x)|} \int_{R_m(x)} \varphi = \varphi(x)$ for EVERY $x \in Q$.
102. By the triangle inequality, for every $x \in Q$, $\Lambda(x) \le M_Q^{\mathrm{dy}}(h - \varphi)(x) + |h(x) - \varphi(x)|$.
103. Therefore $\{\Lambda > \eta\} \subseteq \{M_Q^{\mathrm{dy}}(h - \varphi) > \eta / 2\} \cup \{|h - \varphi| > \eta / 2\}$.
104. Applying line 21 to the first set and Markov's inequality to the second set gives:
105. $|\{x \in Q : \Lambda(x) > \eta\}| \le \frac{2}{\eta} \|h - \varphi\|_{L^1(Q)} + \frac{2}{\eta} \|h - \varphi\|_{L^1(Q)} = \frac{4}{\eta} \|h - \varphi\|_{L^1(Q)} < \frac{4 \varepsilon}{\eta}$.
106. Letting $\varepsilon \downarrow 0$ forces $|\{\Lambda > \eta\}| = 0$ for every $\eta > 0$.
107. Taking the countable union over $\eta = 1/k$ ($k \ge 1$) proves $|\{\Lambda > 0\}| = 0$, i.e. $\Lambda(x) = 0$ a.e. on $Q$, rigorously proving line 16!
108. Verify line 20 existence of maximal cubes in $\mathcal{D}(Q)$: for $x \in E_t$, the nonempty set $\{m \ge 0 : \frac{1}{|R_m(x)|} \int_{R_m(x)} |h| > t\}$ of nonnegative integers has a minimum $m_*$; then $R_{m_*}(x)$ is maximal.
109. Verify line 13 dyadic nesting: in 1D, $[a + j 2^{-m} \ell, a + (j+1) 2^{-m} \ell)$ for $m_1 \le m_2$ either contains or is disjoint from any generation-$m_2$ interval; taking Cartesian products gives the $n$-dimensional property.
110. Verify line 14 volume ratio: bisecting each of the $n$ side lengths divides side length by $2$, so $|\widehat{R}| = 2^n |R|$.
111. Verify line 27 countability of $\mathcal{S}(Q)$: $\mathcal{D}(Q) = \bigcup_{m=0}^\infty \mathcal{D}_m(Q)$ is a countable union of finite sets ($2^{mn}$ cubes at level $m$), hence every subset $\mathcal{S}(Q) \subseteq \mathcal{D}(Q)$ is at most countable.
112. Verify line 28 maximality: for any $R \in \mathcal{B}(Q)$, the set of ancestors of $R$ inside $\mathcal{D}(Q)$ is finite (at most $m + 1$ cubes), so it has an inclusion-maximal element in $\mathcal{B}(Q)$.
113. Verify line 31 when $\mathcal{S}(Q) = \emptyset$: the empty sum is $0 \le e^{-1} |Q|$, holding trivially.
114. Verify line 36 sign and absolute value: $g_R - g_Q = \frac{1}{|R|} \int_R (g(x) - g_Q)\,\mathrm{d}x$, so $|g_R - g_Q| \le \frac{1}{|R|} \int_R |g - g_Q|$.
115. Verify line 36 monotonicity of integral: since $|g - g_Q| \ge 0$ and $R \subset \widehat{R}$, $\int_R |g - g_Q| \le \int_{\widehat{R}} |g - g_Q|$.
116. Verify line 41 integrability: since $f \in L^1_{\mathrm{loc}}(\mathbb{R}^n)$ and $Q$ is bounded, $|g - g_Q| \in L^1(Q)$.
117. Verify line 46 when $\mathcal{F}_k = \emptyset$: then $\mathcal{F}_{k+1} = \emptyset$, $U_{k+1} = \emptyset$, $|U_{k+1}| = 0 \le e^{-(k+1)} |Q_0|$, and (I1)-(I4) hold verbatim.
118. Verify line 47: every $Q \in \mathcal{F}_k$ is an axes-parallel half-open cube in $\mathbb{R}^n$, so $\frac{1}{|Q|} \int_Q |g - g_Q| \le \|g\|_* = 1 < e$.
119. Verify line 59 interchange of sums: all terms $|R| \ge 0$ are nonnegative, so Tonelli justifies summing over $Q \in \mathcal{F}_k$ and $R \in \mathcal{S}(Q)$.
120. Verify line 60 uniqueness of $Q \in \mathcal{F}_k$: since $\mathcal{F}_k$ is pairwise disjoint and $R \subset Q$, at most one $Q \in \mathcal{F}_k$ can contain $R$.
121. Verify line 65 disjointness: for distinct $Q, Q' \in \mathcal{F}_k$, $Q \cap Q' = \emptyset$, and for each $Q$, $Q \cap U_{k+1} = \bigcup_{R \in \mathcal{S}(Q)} R$.
122. Verify line 66 tighter bound: in fact $|g(x)| \le e + k \cdot 2^n e$, and using $e \le 2^n e$ (valid for all $n \ge 1$) gives $(k + 1) 2^n e$ cleanly.
123. Verify line 73 floor inequalities: for any real $u > 0$, $\lfloor u \rfloor \le u < \lfloor u \rfloor + 1$; multiplying by $2^n e > 0$ gives line 73.
124. Verify line 75 exponential algebra: $e \cdot e^{-\lambda / (2^n e)} = e^{1 - \lambda / (2^n e)} > e^{1 - (k + 1)} = e^{-k}$ because $1 - \lambda / (2^n e) > -k$.
125. Verify line 77 strict inequality: since $0 < \lambda < 2^n e$, $1 - \lambda / (2^n e) > 0$, so $e \cdot e^{-\lambda / (2^n e)} > 1$.
126. Verify line 81 inclusion: if $x \in E(\lambda) \setminus U_k$, then $x \in Q_0 \setminus U_k$ and $|g(x)| > \lambda \ge k \cdot 2^n e$, so $x \in N_k$.
127. Verify measurability of $E(\lambda)$ and $U_k$: $g$ is Lebesgue measurable and each $U_k$ is a countable union of half-open cubes (hence Borel measurable).
128. Verify dimension $n = 1$: $2^1 = 2$, $\mathcal{D}_m(Q)$ bisects intervals into $2$ halves, and every step holds identically with exponent $-\lambda / (2 e \|f\|_*)$.
129. Verify open or closed cubes $Q_0$: replacing $[a_j, a_j + \ell)$ by $(a_j, a_j + \ell)$ or $[a_j, a_j + \ell]$ alters $Q_0$ by a null set $\partial Q_0$ of measure $0$, leaving $f_{Q_0}$, $|Q_0|$, and $|\{x \in Q_0 : |f - f_{Q_0}| > \lambda\}|$ unchanged.
130. Verify why $\alpha = e$ was optimal in $\alpha^{-\lambda / (2^n \alpha)} = \exp(-\frac{\ln \alpha}{2^n \alpha} \lambda)$: the function $\alpha \mapsto \frac{\ln \alpha}{\alpha}$ on $(1, \infty)$ attains its global maximum $\frac{1}{e}$ at $\alpha = e$!
131. Verify line 90 Gamma integral: substituting $u = \lambda / (2^n e \|f\|_*)$ gives $p (2^n e \|f\|_*)^p \int_0^\infty u^{p-1} e^{-u}\,\mathrm{d}u = p \Gamma(p) (2^n e \|f\|_*)^p = \Gamma(p + 1) (2^n e \|f\|_*)^p$.
132. Verify line 91 exponential integrability: for $0 < c < (2^n e)^{-1}$, $\frac{1}{|Q_0|} \int_{Q_0} e^{c |f - f_{Q_0}| / \|f\|_*} = 1 + \frac{c}{|Q_0| \|f\|_*} \int_0^\infty e^{c \lambda / \|f\|_*} |\{|f - f_{Q_0}| > \lambda\}|\,\mathrm{d}\lambda \le 1 + \frac{c e}{1 / (2^n e) - c} < \infty$.
133. Check that every bound held uniformly over ALL cubes $Q_0 \subset \mathbb{R}^n$ with constants depending ONLY on the dimension $n$.
134. Check line 5 ($\|f\|_* = 0$) and line 87 ($\|f\|_* > 0$): both regimes satisfy the claimed exponential tail estimate.
135. Check $k = 1$: $Q_0 \notin \mathcal{B}(Q_0)$ gives $|U_1| \le e^{-1} |Q_0|$ and $|g| \le e \le 2^n e$ a.e. on $Q_0 \setminus U_1$.
136. Check $k = 2$: each $R \in \mathcal{F}_2$ has parent $Q \in \mathcal{F}_1$ with $|g_Q| \le 2^n e$ and $|g_R - g_Q| \le 2^n e$, so $|g_R| \le 2 \cdot 2^n e$.
137. Note line 25 re-centers at the current cube average $g_Q$, keeping $\frac{1}{|Q|} \int_Q |g - g_Q| \le 1 < e$ across all $k$.
138. Thus line 47 requires no $L^\infty$ bound on $g$ at any generation $k \ge 0$.
139. Note line 36 used only $|\widehat{R}| = 2^n |R|$ and $\widehat{R} \notin \mathcal{B}(Q)$.
140. Disjointness of $\mathcal{S}(Q)$ is what turns the sum of integrals in line 31 into $\int_{\bigcup \mathcal{S}(Q)} |g - g_Q| \le \int_Q |g - g_Q|$.
141. Density of $C(\overline{Q})$ in $L^1(Q)$ (line 100) holds on every bounded cube $Q \subset \mathbb{R}^n$.
142. Check line 102: $|\frac{1}{|R_m(x)|} \int_{R_m(x)} h - h(x)| \le M_Q^{\mathrm{dy}}(h - \varphi)(x) + |\frac{1}{|R_m(x)|} \int_{R_m(x)} \varphi - \varphi(x)| + |\varphi(x) - h(x)|$.
143. Sending $m \to \infty$ kills the middle term by line 101, proving line 102.
144. Markov's inequality in line 105 gives $|\{|h - \varphi| > \eta/2\}| \le \frac{2}{\eta} \|h - \varphi\|_{L^1(Q)}$.
145. Finally, $|\bigcap_{k=0}^\infty U_k| \le \lim_{k \to \infty} e^{-k} |Q_0| = 0$, confirming $|g| < \infty$ a.e. on $Q_0$.
146. Combining all stages establishes the uniform exponential tail bound for all cubes $Q_0$ and all $\lambda > 0$.
147. This completes the proof.
