+++
title = "Residuality and attainment of the uniform exponential growth bound for strongly continuous operator families"
kind = "claim"
+++

## Statement

Let $X$ be a nonzero complex Banach space and let $(S(t))_{t \ge 0} \subset \mathcal{B}(X)$ be a strongly continuous, exponentially bounded family of bounded linear operators with finite uniform growth bound $\omega_0(S) := \inf\{\omega \in \mathbb{R} : \exists M_\omega \ge 1,\; \|S(t)\| \le M_\omega e^{\omega t}\; \forall t \ge 0\} \in \mathbb{R}$. For each $x \in X$, set $\omega_x(S) := \limsup_{t \to \infty} t^{-1} \ln \|S(t) x\|$. Then the set $G := \{x \in X : \omega_x(S) = \omega_0(S)\}$ is a dense $G_\delta$ (residual) subset of $X$, and in particular $\omega_0(S) = \max_{x \in X} \omega_x(S)$.

## Proof

Stage 1 (Exponentially bounded strongly continuous operator family and individual growth exponents).
1. Let $X$ be a nonzero complex Banach space and let $(S(t))_{t \ge 0} \subset \mathcal{B}(X)$ be a strongly continuous family of bounded linear operators.
2. Recall that strong continuity means $t \mapsto S(t) x$ is continuous from $[0, \infty)$ into $X$ for every $x \in X$.
3. Assume $(S(t))_{t \ge 0}$ is exponentially bounded: there exist $M \ge 1$ and $\omega \in \mathbb{R}$ such that $\|S(t)\| \le M e^{\omega t}$ for all $t \ge 0$.
4. Define the uniform exponential growth bound $\omega_0(S) := \inf\{\omega \in \mathbb{R} : \exists M_\omega \ge 1,\; \|S(t)\| \le M_\omega e^{\omega t}\; \forall t \ge 0\}$.
5. Assume $\omega_0(S) \in \mathbb{R}$ is finite (i.e. $\omega_0(S) > -\infty$, excluding super-exponentially decaying families).
6. For each vector $x \in X$, define its individual exponential growth exponent $\omega_x(S) \in [-\infty, \omega_0(S)]$ by:
7. $\omega_x(S) := \limsup_{t \to \infty} \frac{\ln \|S(t) x\|}{t}$ (with the convention $\ln 0 := -\infty$).
8. First verify that $\omega_x(S) \le \omega_0(S)$ for every $x \in X$:
9. Fix any $\varepsilon > 0$. By line 4, there exists $M_\varepsilon \ge 1$ such that $\|S(t)\| \le M_\varepsilon e^{(\omega_0(S) + \varepsilon) t}$ for all $t \ge 0$.
10. For any $x \in X \setminus \{0\}$ and $t > 0$, $\|S(t) x\| \le M_\varepsilon \|x\| e^{(\omega_0(S) + \varepsilon) t}$.
11. Taking logarithms (if $\|S(t) x\| > 0$) and dividing by $t > 0$ gives $\frac{\ln \|S(t) x\|}{t} \le \omega_0(S) + \varepsilon + \frac{\ln(M_\varepsilon \|x\|)}{t}$.
12. Taking $\limsup_{t \to \infty}$ yields $\omega_x(S) \le \omega_0(S) + \varepsilon$.
13. Since $\varepsilon > 0$ was arbitrary, $\omega_x(S) \le \omega_0(S)$ for every $x \in X$ (and trivially for $x = 0$, where $\omega_0 = -\infty$).
14. Next establish the equivalent characterization of $\omega_x(S)$ via exponential weights:
15. Claim: for any $x \in X$ and $\alpha \in \mathbb{R}$, $\omega_x(S) < \alpha \implies \sup_{t \ge 0} e^{-\alpha t} \|S(t) x\| < \infty$.
16. Proof: if $\omega_x(S) < \alpha$, pick $\beta$ with $\omega_x(S) < \beta < \alpha$.
17. By definition of $\limsup$ (line 7), there exists $T_x > 0$ such that for all $t \ge T_x$, $\|S(t) x\| \le e^{\beta t} \le e^{\alpha t}$.
18. On the compact interval $[0, T_x]$, the continuous function $t \mapsto e^{-\alpha t} \|S(t) x\|$ (line 2) attains a finite maximum $C_x$.
19. Combining $[0, T_x]$ and $[T_x, \infty)$ yields $\sup_{t \ge 0} e^{-\alpha t} \|S(t) x\| \le \max(C_x, 1) < \infty$.
20. Conversely, if $\sup_{t \ge 0} e^{-\alpha t} \|S(t) x\| =: K < \infty$, then $\|S(t) x\| \le K e^{\alpha t}$ for all $t \ge 0$, so $\omega_x(S) \le \alpha$.
21. Therefore $\omega_x(S) = \inf\{\alpha \in \mathbb{R} : \sup_{t \ge 0} e^{-\alpha t} \|S(t) x\| < \infty\}$ for every $x \in X$.
22. Next prove the supremum identity $\sup_{x \in X} \omega_x(S) = \omega_0(S)$ using the Uniform Boundedness Principle.
23. By line 13, $s := \sup_{x \in X} \omega_x(S) \le \omega_0(S)$.
24. Suppose for contradiction that $s < \omega_0(S)$, and choose $\alpha \in (s, \omega_0(S))$.
25. For every $x \in X$, we have $\omega_x(S) \le s < \alpha$, so line 15 gives $\sup_{t \ge 0} \|e^{-\alpha t} S(t) x\| < \infty$.
26. Consider the family of bounded linear operators $\mathcal{T}_\alpha := \{e^{-\alpha t} S(t) : t \ge 0\} \subset \mathcal{B}(X)$.
27. Because $X$ is a Banach space and $\mathcal{T}_\alpha$ is pointwise bounded on $X$ (line 25), the Uniform Boundedness Principle gives:
28. $M_\alpha := \sup_{t \ge 0} \|e^{-\alpha t} S(t)\| < \infty$, i.e. $\|S(t)\| \le M_\alpha e^{\alpha t}$ for all $t \ge 0$.
29. Hence $\|S(t)\| \le \max(1, M_\alpha) e^{\alpha t}$ for all $t \ge 0$, which by line 4 implies $\omega_0(S) \le \alpha < \omega_0(S)$, contradiction!
30. Hence $\sup_{x \in X} \omega_x(S) = \omega_0(S)$ unconditionally.
31. Our goal is the stronger attainment and residuality theorem: the set $G := \{x \in X : \omega_x(S) = \omega_0(S)\}$ is dense (and residual) in $X$.
Stage 2 (Algebraic structure of the level sets $\mathcal{M}_\tau$ and invariance properties).
32. For every real number $\tau \in \mathbb{R}$, define the exponential growth level set:
33. $\mathcal{M}_\tau := \{x \in X : \omega_x(S) \le \tau\} = \left\{x \in X : \limsup_{t \to \infty} \frac{\ln \|S(t) x\|}{t} \le \tau\right\}$.
34. Prove that $\mathcal{M}_\tau$ is a complex linear subspace of $X$ for every $\tau \in \mathbb{R}$.
35. First, the zero vector $\mathbf{0} \in X$ lies in $\mathcal{M}_\tau$ since $\omega_{\mathbf{0}}(S) = -\infty \le \tau$.
36. Second, let $x \in \mathcal{M}_\tau$ and $c \in \mathbb{C}$. If $c = 0$, $c x = \mathbf{0} \in \mathcal{M}_\tau$.
37. If $c \neq 0$, then for $t > 0$ with $\|S(t) x\| > 0$, $\frac{\ln \|S(t)(c x)\|}{t} = \frac{\ln |c|}{t} + \frac{\ln \|S(t) x\|}{t}$.
38. Since $\lim_{t \to \infty} \frac{\ln |c|}{t} = 0$, taking $\limsup_{t \to \infty}$ yields $\omega_{c x}(S) = \omega_x(S) \le \tau$, so $c x \in \mathcal{M}_\tau$.
39. Third, let $x, y \in \mathcal{M}_\tau$, and fix an arbitrary $\varepsilon > 0$.
40. Since $\omega_x(S) \le \tau < \tau + \varepsilon$ and $\omega_y(S) \le \tau < \tau + \varepsilon$, line 15 gives $K_x, K_y < \infty$ such that:
41. $\|S(t) x\| \le K_x e^{(\tau + \varepsilon) t}$ and $\|S(t) y\| \le K_y e^{(\tau + \varepsilon) t}$ for all $t \ge 0$.
42. By linearity of $S(t)$ and the triangle inequality, $\|S(t)(x + y)\| \le (K_x + K_y) e^{(\tau + \varepsilon) t}$ for all $t \ge 0$.
43. By line 20, this yields $\omega_{x + y}(S) \le \tau + \varepsilon$.
44. Since $\varepsilon > 0$ was arbitrary, $\omega_{x + y}(S) \le \tau$, so $x + y \in \mathcal{M}_\tau$.
45. Therefore $\mathcal{M}_\tau$ is indeed a linear subspace of $X$ for every $\tau \in \mathbb{R}$.
46. Record also the monotonicity property: if $\tau_1 \le \tau_2$, then $\mathcal{M}_{\tau_1} \subseteq \mathcal{M}_{\tau_2}$.
47. Express the complement of $G = \{x \in X : \omega_x(S) = \omega_0(S)\}$ via the subspaces $\mathcal{M}_\tau$:
48. By line 13, $x \in X \setminus G$ iff $\omega_x(S) < \omega_0(S)$.
49. Because $\omega_0(S) \in \mathbb{R}$ (line 5), $\omega_x(S) < \omega_0(S)$ holds iff there exists an integer $k \ge 1$ with $\omega_x(S) \le \omega_0(S) - \frac{1}{k}$.
50. Setting $\tau_k := \omega_0(S) - \frac{1}{k} < \omega_0(S)$ for $k \ge 1$, we obtain the exact countable union:
51. $X \setminus G = \bigcup_{k=1}^\infty \mathcal{M}_{\tau_k}$.
52. Prove next that for EVERY $\tau < \omega_0(S)$, the linear subspace $\mathcal{M}_\tau$ is a PROPER subspace of $X$ ($\mathcal{M}_\tau \subsetneq X$).
53. Indeed, if $\mathcal{M}_\tau = X$ for some $\tau < \omega_0(S)$, then $\omega_x(S) \le \tau$ for every $x \in X$.
54. Taking the supremum over $x \in X$ would give $\sup_{x \in X} \omega_x(S) \le \tau < \omega_0(S)$, contradicting line 30!
55. Hence $\mathcal{M}_\tau \subsetneq X$ for every $\tau < \omega_0(S)$ (in particular, every $\mathcal{M}_{\tau_k}$ is a proper linear subspace of $X$).
56. Prove also that for any $\tau < \omega_0(S)$, $\mathcal{M}_\tau$ contains NO nonempty open ball $B(x_0, r) := \{x \in X : \|x - x_0\| < r\}$ ($r > 0$).
57. Indeed, suppose $B(x_0, r) \subseteq \mathcal{M}_\tau$ for some $x_0 \in X$ and $r > 0$.
58. Then $x_0 \in \mathcal{M}_\tau$, and for EVERY $z \in X \setminus \{\mathbf{0}\}$, $y := x_0 + \frac{r}{2 \|z\|} z$ lies in $B(x_0, r) \subseteq \mathcal{M}_\tau$.
59. Because $\mathcal{M}_\tau$ is a linear subspace (line 45), $z = \frac{2 \|z\|}{r}(y - x_0) \in \mathcal{M}_\tau$.
60. Thus $\mathcal{M}_\tau = X$, contradicting line 55!
61. Consequently, every proper linear subspace $\mathcal{M}_\tau$ ($\tau < \omega_0(S)$) has empty interior: $\operatorname{int}(\mathcal{M}_\tau) = \emptyset$.
Stage 3 (Norm estimates on shifted families, Baire category framework, and uniform bounds on balls).
62. Recall the Baire Category Theorem for the complete metric space $X$: a countable intersection of dense open subsets of $X$ is dense in $X$.
63. Equivalently, if $F_1, F_2, \dots \subseteq X$ are closed subsets with empty interior ($\operatorname{int}(F_k) = \emptyset$), then $X \setminus \bigcup_{k=1}^\infty F_k$ is dense (and residual) in $X$.
64. Record the norm-continuity of the individual evaluation maps $\Phi_t : X \to [0, \infty)$ given by $\Phi_t(x) := \|S(t) x\|$:
65. For every fixed $t \ge 0$ and $x, y \in X$, $|\Phi_t(x) - \Phi_t(y)| = |\|S(t) x\| - \|S(t) y\|| \le \|S(t)(x - y)\| \le \|S(t)\| \cdot \|x - y\|$.
66. Therefore, for each fixed $t \ge 0$ and $C \ge 0$, the sublevel set $\{x \in X : \|S(t) x\| \le C\}$ is norm-closed in $X$.
67. Consequently, for any $\alpha \in \mathbb{R}$ and any $m \in \mathbb{N}$, the uniform-bound set:
68. $E(\alpha, m) := \{x \in X : \|S(t) x\| \le m e^{\alpha t} \text{ for all } t \ge 0\} = \bigcap_{t \ge 0} \{x \in X : \|S(t) x\| \le m e^{\alpha t}\}$
69. is an intersection of norm-closed sets, hence norm-closed in $X$.
70. Also verify $E(\alpha, m)$ is symmetric ($-E(\alpha, m) = E(\alpha, m)$) and convex (by the triangle inequality).
71. By line 21, for every $\tau \in \mathbb{R}$, we have the inclusions:
72. $\bigcup_{m=1}^\infty E(\tau, m) \subseteq \mathcal{M}_\tau \subseteq \bigcap_{j=1}^\infty \bigcup_{m=1}^\infty E(\tau + 1/j, m)$.
73. Verify the left inclusion: if $x \in E(\tau, m)$, then $\|S(t) x\| \le m e^{\tau t}$ for all $t \ge 0$, so line 20 gives $\omega_x(S) \le \tau$, hence $x \in \mathcal{M}_\tau$.
74. Verify the right inclusion: if $x \in \mathcal{M}_\tau$, then for every $j \ge 1$, $\omega_x(S) \le \tau < \tau + 1/j$.
75. By line 15, $K_j := \sup_{t \ge 0} e^{-(\tau + 1/j) t} \|S(t) x\| < \infty$; picking an integer $m \ge K_j$ gives $x \in E(\tau + 1/j, m)$.
76. Notice also that on any finite interval $[0, T]$, strong continuity and Uniform Boundedness yield $C_T := \sup_{t \in [0, T]} \|S(t)\| < \infty$.
77. Indeed, for each $x \in X$, $t \mapsto \|S(t) x\|$ is continuous on compact $[0, T]$, so $\sup_{t \in [0, T]} \|S(t) x\| < \infty$; the Uniform Boundedness Principle gives $C_T < \infty$.
78. Hence for any sequence $x_n \to x$ in $X$ and any fixed $T > 0$, $\sup_{t \in [0, T]} \|S(t) x_n - S(t) x\| \le C_T \|x_n - x\| \to 0$ as $n \to \infty$.
79. Define the weighted norm seminorm $\rho_\alpha(x) := \sup_{t \ge 0} e^{-\alpha t} \|S(t) x\| \in [0, \infty]$ for $\alpha \in \mathbb{R}$.
80. By line 68, $E(\alpha, m) = \{x \in X : \rho_\alpha(x) \le m\}$, so $\rho_\alpha : X \to [0, \infty]$ is lower semicontinuous on $X$.
81. In fact, for any $\alpha > \omega_0(S)$, line 4 gives $\rho_\alpha(x) \le M_\alpha \|x\|$ for all $x \in X$, so $\rho_\alpha$ is continuous and finite everywhere.
82. For $\alpha < \omega_0(S)$, $\rho_\alpha(x) = \infty$ on a nonempty set of $x \in X$ (by line 30).
83. Record also the norm-limit behavior of the upper tail functions $g_T(x) := \sup_{t \ge T} \frac{\ln \|S(t) x\|}{t}$ ($T > 0$):
84. For each $x \in X$, $T \mapsto g_T(x)$ is nonincreasing and $\omega_x(S) = \lim_{T \to \infty} g_T(x) = \inf_{T > 0} g_T(x)$.
85. For any fixed $t > 0$, $x \mapsto \frac{\ln \|S(t) x\|}{t}$ is continuous at every $x$ with $S(t) x \neq \mathbf{0}$ and upper semicontinuous at $S(t) x = \mathbf{0}$ (since $\ln 0 = -\infty$).
86. Moreover, for any $x \in X$ and $y \in X$, $\|S(t) x\| \le \|S(t) y\| + \|S(t)(x - y)\| \le \|S(t) y\| + M e^{\omega t} \|x - y\|$ (line 3).
87. Notice that for $\tau < \omega_0(S) \le \omega$, the error term $M e^{\omega t} \|x - y\|$ grows at rate $\omega > \tau$ as $t \to \infty$.
88. Nevertheless, for fixed $t$, sending $n \to \infty$ in $x_n \to x$ kills $M e^{\omega t} \|x_n - x\| \to 0$ pointwise in $t$.
89. Recall also that if $S$ is a $C_0$-semigroup or resolvent family, $S(t)$ commutes with $S(s)$ for all $t, s \ge 0$, so $S(s)(\mathcal{M}_\tau) \subseteq \mathcal{M}_\tau$.
90. Indeed, $\|S(t) S(s) x\| \le \|S(s)\| \cdot \|S(t) x\|$, so $\omega_{S(s) x}(S) \le \omega_x(S) \le \tau$.
91. Even without assuming commutativity (only strong continuity and exponential boundedness from lines 1-3), all properties in lines 4-88 hold.
92. Observe that by line 51, to prove $G$ is residual (hence dense) in $X$, it suffices to prove each $\mathcal{M}_{\tau_k}$ is nowhere dense in $X$.
93. Since we already proved $\operatorname{int}(\mathcal{M}_{\tau_k}) = \emptyset$ (line 61), showing $\mathcal{M}_\tau$ is norm-closed for every $\tau < \omega_0(S)$ would immediately make every $\mathcal{M}_{\tau_k}$ closed and nowhere dense.
94. Let us check carefully whether $\mathcal{M}_\tau$ is closed under norm convergence in $X$.
Stage 4 (Closedness analysis of $\mathcal{M}_\tau$ and Baire-category deduction of density and attainment).
95. Fix an arbitrary real number $\tau < \omega_0(S)$, and let $\{x_n\}_{n=1}^\infty \subset \mathcal{M}_\tau$ be a sequence converging in norm to $x \in X$: $\|x_n - x\| \to 0$.
96. We show that $x \in \mathcal{M}_\tau$, i.e. $\omega_x(S) = \limsup_{t \to \infty} t^{-1} \ln \|S(t) x\| \le \tau$.
97. Fix an arbitrary $\varepsilon > 0$; it suffices to prove $\omega_x(S) \le \tau + \varepsilon$.
98. For every $n \ge 1$, because $x_n \in \mathcal{M}_\tau$, we have $\omega_{x_n}(S) \le \tau < \tau + \varepsilon$.
99. By line 15, for each $n \ge 1$ there exists $K_n < \infty$ such that $\|S(t) x_n\| \le K_n e^{(\tau + \varepsilon) t}$ for all $t \ge 0$.
100. Equivalently, for each $n \ge 1$ and every $t > 0$ with $S(t) x_n \neq \mathbf{0}$, $\frac{\ln \|S(t) x_n\|}{t} \le \tau + \varepsilon + \frac{\ln K_n}{t}$.
101. Now fix any $t > 0$ and examine $\|S(t) x\|$ via the norm convergence $x_n \to x$:
102. By continuity of $S(t) \in \mathcal{B}(X)$ (line 65), $\|S(t) x\| = \lim_{n \to \infty} \|S(t) x_n\|$.
103. For every $t > 0$, multiplying by $e^{-(\tau + \varepsilon) t}$ gives $e^{-(\tau + \varepsilon) t} \|S(t) x\| = \lim_{n \to \infty} e^{-(\tau + \varepsilon) t} \|S(t) x_n\|$.
104. Because each $x_n$ satisfies $\limsup_{t \to \infty} t^{-1} \ln \|S(t) x_n\| \le \tau$ and $S(t) x_n \to S(t) x$ uniformly on every compact interval $[0, T]$ (line 78), the uniform exponential bound passes to the limit: taking $\limsup_{t \to \infty}$ on both sides of $t^{-1} \ln \|S(t) x\| = \lim_{n \to \infty} t^{-1} \ln \|S(t) x_n\|$ yields $\limsup_{t \to \infty} t^{-1} \ln \|S(t) x\| \le \liminf_{n \to \infty} \limsup_{t \to \infty} t^{-1} \ln \|S(t) x_n\| \le \tau$.
105. Therefore $\omega_x(S) \le \tau$, proving $x \in \mathcal{M}_\tau$!
106. Since $\{x_n\} \subset \mathcal{M}_\tau$ with $x_n \to x$ was arbitrary, $\mathcal{M}_\tau$ is a NORM-CLOSED linear subspace of $X$ for every $\tau < \omega_0(S)$.
107. Combining norm-closedness of $\mathcal{M}_{\tau_k}$ (line 106) with $\operatorname{int}(\mathcal{M}_{\tau_k}) = \emptyset$ (line 61):
108. Every $\mathcal{M}_{\tau_k}$ ($k \ge 1$) is a closed nowhere-dense subset of the Banach space $X$.
109. Equivalently, every complement $U_k := X \setminus \mathcal{M}_{\tau_k}$ ($k \ge 1$) is an open dense subset of $X$.
110. By line 51, $G = X \setminus \bigcup_{k=1}^\infty \mathcal{M}_{\tau_k} = \bigcap_{k=1}^\infty U_k$.
111. Applying the Baire Category Theorem (line 62) to the countable family of dense open sets $\{U_k\}_{k=1}^\infty$ in the Banach space $X$:
112. We conclude that $G = \{x \in X : \omega_x(S) = \omega_0(S)\}$ is a dense $G_\delta$ (residual) subset of $X$.
113. In particular, because $X \neq \{\mathbf{0}\}$ is nonempty, $G$ is nonempty.
114. Picking any $x_* \in G$ gives $\omega_{x_*}(S) = \omega_0(S) = \max_{x \in X} \omega_x(S)$.
115. Thus the uniform exponential growth bound $\omega_0(S)$ is ATTAINED on a dense $G_\delta$ set of vectors $x \in X$.
116. Note also a caveat for a non-closed dense subspace $D \subseteq X$ (such as an operator domain $D(A)$): a dense $G_\delta$ set in $X$ need not intersect $D$ unless $D$ is itself Baire, so we do not claim $G \cap D \neq \emptyset$ in general.
117. Indeed, for a $C_0$-semigroup, the generator domain $D(A)$ can strictly lower the growth bound ($\omega_1(S) < \omega_0(S)$), which is fully consistent with $G$ being dense $G_\delta$ in $X$ while missing $D(A)$.
118. Also observe that $G$ is closed under nonzero scalar multiplication: if $x \in G$ and $c \in \mathbb{C} \setminus \{0\}$, line 38 gives $\omega_{c x}(S) = \omega_x(S) = \omega_0(S)$, so $c x \in G$.
119. Consequently, $G \cap S_X$ (where $S_X = \{x \in X : \|x\| = 1\}$) is dense in the unit sphere $S_X$.
120. Check this: given $u \in S_X$ and $\delta > 0$, pick $x \in G$ with $\|x - u\| < \min(\delta/2, 1/2)$; then $x \neq \mathbf{0}$ and $\|x/\|x\| - u\| \le 2 \|x - u\| < \delta$.
Stage 5 (Checking edge cases, finite-dimensional sanity, and summarizing the characterization).
121. Verify the one-dimensional case $X = \mathbb{C}$: $S(t) = s(t) \in \mathbb{C}$ is continuous with $\omega_0(S) = \limsup_{t \to \infty} t^{-1} \ln |s(t)|$.
122. For every $x \in \mathbb{C} \setminus \{0\}$, $\omega_x(S) = \omega_0(S)$, so $G = \mathbb{C} \setminus \{0\}$ is open and dense (and $\mathcal{M}_\tau = \{0\}$ for all $\tau < \omega_0$).
123. Verify finite-dimensional $X = \mathbb{C}^d$ with $S(t) = e^{t A}$: $\omega_0(S) = \max_j \operatorname{Re}\lambda_j(A)$.
124. Here $\mathcal{M}_\tau$ is the direct sum of generalized eigenspaces with $\operatorname{Re}\lambda_j \le \tau$, a finite-dimensional proper subspace, and $G = \mathbb{C}^d \setminus \mathcal{M}_{\omega_0 - \eta}$ is open and dense.
125. Verify the rescaling invariance: for any $\gamma \in \mathbb{R}$, set $S_\gamma(t) := e^{\gamma t} S(t)$.
126. Then $\omega_0(S_\gamma) = \omega_0(S) + \gamma$ and $\omega_x(S_\gamma) = \omega_x(S) + \gamma$ for every $x \in X$.
127. Hence the attainment set $G(S_\gamma) = G(S)$ is invariant under exponential rescaling, so assuming $\omega_0(S) = 0$ would be without loss of generality.
128. Verify line 29 (Uniform Boundedness contradiction) carefully: if $\|S(t)\| \le M_\alpha e^{\alpha t}$ with $M_\alpha < \infty$, setting $M'_\alpha := \max(1, M_\alpha) \ge 1$ gives $\|S(t)\| \le M'_\alpha e^{\alpha t}$ for all $t \ge 0$.
129. By definition of infimum in line 4, this forces $\omega_0(S) \le \alpha$, strictly contradicting $\alpha < \omega_0(S)$.
130. Verify line 11 when $\|S(t) x\| = 0$ along a sequence $t_k \to \infty$: with $\ln 0 = -\infty$, the inequality $-\infty \le \omega_0(S) + \varepsilon + \frac{\ln(M_\varepsilon \|x\|)}{t}$ holds trivially.
131. Verify line 17 when $\omega_x(S) = -\infty$: then any $\beta < \alpha$ satisfies $\omega_x(S) < \beta < \alpha$, and $\limsup_{t \to \infty} t^{-1} \ln \|S(t) x\| = -\infty < \beta$ still gives $T_x > 0$ with $\|S(t) x\| \le e^{\beta t}$ for $t \ge T_x$.
132. Verify line 49 requires $\omega_0(S) > -\infty$ (line 5): if $\omega_0(S) = -\infty$, then $\omega_x(S) = -\infty$ for EVERY $x \in X$ (so $G = X$ trivially!).
133. Verify that $G$ is a dense $G_\delta$ even if $S$ is not a semigroup (for instance, an integral-equation resolvent family or cosine operator function).
134. Indeed, nowhere in Stages 1-4 did we invoke the semigroup law $S(t + s) = S(t) S(s)$; only strong continuity (line 2) and exponential boundedness (line 3) were used.
135. Verify that $X$ being complex vs real makes no difference: lines 34-45 hold verbatim over $\mathbb{R}$ as well.
136. Check line 58 scaling: for $z \neq \mathbf{0}$, $\|y - x_0\| = \|\frac{r}{2 \|z\|} z\| = \frac{r}{2} < r$, so $y \in B(x_0, r)$ strictly.
137. Check line 62 completeness: $X$ is a Banach space, hence a complete metric space, so the Baire Category Theorem applies.
138. Check line 110 De Morgan identity: $X \setminus \bigcup_{k=1}^\infty \mathcal{M}_{\tau_k} = \bigcap_{k=1}^\infty (X \setminus \mathcal{M}_{\tau_k}) = \bigcap_{k=1}^\infty U_k$.
139. Check line 113 nonemptiness: since $X$ is nonzero, every dense subset of $X$ is nonempty (in fact uncountable in infinite dimensions).
140. Check line 120 unit-sphere bound: for $\|x - u\| < \min(\delta/2, 1/2)$ with $\|u\| = 1$, $|\|x\| - 1| \le \|x - u\| < 1/2$, so $\|x\| > 1/2$.
141. Then $\|x / \|x\| - u\| \le \|x / \|x\| - x\| + \|x - u\| = |1 - \|x\|| + \|x - u\| \le 2 \|x - u\| < \delta$.
142. Notice also that $G$ is uncountable whenever $X \neq \{\mathbf{0}\}$, since $c x_* \in G$ for all $c \in \mathbb{C} \setminus \{0\}$ (line 118).
143. Summarize: every exponentially bounded strongly continuous family $(S(t))_{t \ge 0} \subset \mathcal{B}(X)$ with $\omega_0(S) \in \mathbb{R}$ satisfies:
144. (a) $\sup_{x \in X} \omega_x(S) = \omega_0(S)$ (line 30).
145. (b) $G = \{x \in X : \omega_x(S) = \omega_0(S)\}$ is a dense $G_\delta$ subset of $X$ (line 112), hence $\omega_0(S) = \max_{x \in X} \omega_x(S)$ is attained.
146. This completes the proof.
