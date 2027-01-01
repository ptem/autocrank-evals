+++
title = "Finiteness of the off-diagonal double-multiple-root locus for linear perturbations over finite fields"
kind = "claim"

[[checks]]
id = "check-bivariate-gcd-fp"
kind = "falsification"
path = "checks/check-bivariate-gcd-fp.py"
desc = "Check trivial off-diagonal bivariate GCD of H_f and e_{f'} over finite fields"
+++

## Statement

Let $\mathbb{F}_q$ be a finite field of prime characteristic $p$, and let $f \in \mathbb{F}_q[T]$ be a monic polynomial of degree $d \ge 3$ with $p \nmid d$. Define $e_f(x, y) := \frac{f(x) - f(y)}{x - y}$, $H_f(x, y) := \frac{e_f(x, y) - f'(x)}{x - y}$, and $e_{f'}(x, y) := \frac{f'(x) - f'(y)}{x - y}$ in $\mathbb{F}_q[x, y]$. Then $Z_f^{\circ} := \{(x, y) \in \overline{\mathbb{F}}_q^2 : x \neq y,\; H_f(x, y) = 0,\; e_{f'}(x, y) = 0\}$ has $|Z_f^{\circ}| \le (d - 2)^2$, and at most $\frac{1}{2}(d - 2)^2$ pairs $(s, b) \in \mathbb{F}_q^2$ give $f(T) + s T + b$ two distinct multiple roots in $\overline{\mathbb{F}}_q$.

## Proof

Stage 1 (Setup and bivariate difference-quotient polynomials over $\mathbb{F}_q$).
1. Let $\mathbb{F}_q$ be a finite field of prime characteristic $p \ge 2$ with algebraic closure $K := \overline{\mathbb{F}}_q$.
2. Fix monic $f(T) = T^d + a_{d-1} T^{d-1} + \dots + a_0 \in \mathbb{F}_q[T]$ of degree $d \ge 3$ with $p \nmid d$.
3. Since $p \nmid d$, the formal derivative $f'(T) = d T^{d-1} + \dots + a_1$ has exact degree $d - 1 \ge 2$.
4. For $(s, b) \in \mathbb{F}_q^2$, consider $f_{s, b}(T) := f(T) + s T + b \in \mathbb{F}_q[T]$.
5. A root $x \in K$ of $f_{s, b}$ is multiple iff $f(x) + s x + b = 0$ and $f'(x) + s = 0$.
6. Solving gives $s = -f'(x)$ and $b = x f'(x) - f(x)$ uniquely in terms of $x$.
7. Hence $f_{s, b}$ has two distinct multiple roots $x \neq y$ in $K$ iff $f'(x) = f'(y)$ and $x f'(x) - f(x) = y f'(y) - f(y)$.
8. Substituting $f'(y) = f'(x)$ into the second equality yields $f(x) - f(y) = (x - y) f'(x)$.
9. Define $e_f(x, y) := \frac{f(x) - f(y)}{x - y} \in \mathbb{F}_q[x, y]$.
10. Because $x^k - y^k = (x - y) \sum_{j=0}^{k-1} x^j y^{k-1-j}$, $e_f(x, y)$ has total degree $d - 1$.
11. On $y = x$, we have $e_f(x, x) = \sum_{k=1}^d k a_k x^{k-1} = f'(x)$.
12. Thus $e_f(x, y) - f'(x)$ vanishes on $y = x$ and is divisible by $x - y$ in $\mathbb{F}_q[x, y]$.
13. Set $H_f(x, y) := \frac{e_f(x, y) - f'(x)}{x - y}$ and $e_{f'}(x, y) := \frac{f'(x) - f'(y)}{x - y}$ in $\mathbb{F}_q[x, y]$.
14. For $x \neq y$, $(x, y)$ yields a double multiple root of $f_{s, b}$ iff $H_f(x, y) = 0$ and $e_{f'}(x, y) = 0$.
15. Write $Z_f^{\circ} := \{(x, y) \in K^2 : x \neq y,\; H_f(x, y) = 0,\; e_{f'}(x, y) = 0\}$.
16. We aim to prove $|Z_f^{\circ}| \le (d - 2)^2$ and $|B_f| \le \frac{1}{2}(d - 2)^2$.
17. Expand $H_k(x, y) := \frac{\sum_{j=0}^{k-1} x^j y^{k-1-j} - k x^{k-1}}{x - y} = -\sum_{m=0}^{k-2} (m + 1) x^m y^{k-2-m}$.
18. Then $H_f(x, y) = \sum_{k=2}^d a_k H_k(x, y)$ has top homogeneous part $H_d(x, y)$ (since $a_d = 1$).
19. Its $y^{d-2}$-coefficient is $-1 \neq 0$ in every characteristic, so $\deg_y(H_f) = \deg(H_f) = d - 2 \ge 1$.
20. Likewise $e_{f'}(x, y) = \sum_{k=2}^d k a_k \sum_{j=0}^{k-2} x^j y^{k-2-j}$ has top part $d \sum_{j=0}^{d-2} x^j y^{d-2-j}$.
21. Since $p \nmid d$, its $y^{d-2}$-coefficient is $d \neq 0$, so $\deg_y(e_{f'}) = \deg(e_{f'}) = d - 2 \ge 1$.
22. Note that $e_{f'}(x, y)$ is symmetric in $(x, y)$, whereas $H_f(x, y)$ need not be.
23. Compute $H_f(y, x) = \frac{e_f(x, y) - f'(y)}{y - x} = -\frac{e_f(x, y) - f'(y)}{x - y}$.
24. Adding gives $H_f(x, y) + H_f(y, x) = -\frac{f'(x) - f'(y)}{x - y} = -e_{f'}(x, y)$ identically.
25. Hence $(x, y) \in Z_f^{\circ}$ implies $H_f(y, x) = 0$, so $Z_f^{\circ}$ is symmetric under $(x, y) \mapsto (y, x)$.
26. Moreover, the ideals $(H_f(x, y), e_{f'}(x, y))$ and $(H_f(x, y), H_f(y, x))$ coincide in $K[x, y]$.
27. Write $H_f = (x - y)^a \widetilde{H}_f$ and $e_{f'} = (x - y)^b \widetilde{G}_f$ with $(x - y) \nmid \widetilde{H}_f, \widetilde{G}_f$.
28. On $x \neq y$, $(x, y) \in Z_f^{\circ} \iff \widetilde{H}_f(x, y) = 0$ and $\widetilde{G}_f(x, y) = 0$.
29. Clearly $\deg(\widetilde{H}_f) = d - 2 - a \le d - 2$ and $\deg(\widetilde{G}_f) = d - 2 - b \le d - 2$.
30. By Bezout's theorem, $|Z_f^{\circ}| \le (d - 2)^2$ follows once we show $\gcd(\widetilde{H}_f, \widetilde{G}_f) = 1$ in $K[x, y]$.
31. Equivalently, $H_f$ and $e_{f'}$ share no irreducible factor $P(x, y)$ other than associates of $x - y$.
Stage 2 (Formal Taylor expansions, diagonal vanishing, and partial derivative identities).
32. Define operators $D^{(k)}$ on $K[T]$ by $f(T + u) = \sum_{k=0}^d D^{(k)} f(T) u^k$.
33. Then $D^{(0)} f = f$, $D^{(1)} f = f'$, and $k! D^{(k)} f = f^{(k)}$ in every characteristic.
34. Setting $u = y - x$ yields $f(y) - f(x) = \sum_{k=1}^d D^{(k)} f(x) (y - x)^k$.
35. Dividing by $y - x$ gives $e_f(x, y) = f'(x) + \sum_{k=2}^d D^{(k)} f(x) (y - x)^{k-1}$.
36. Subtracting $f'(x)$ and dividing by $x - y$ gives $H_f(x, y) = -\sum_{k=2}^d D^{(k)} f(x) (y - x)^{k-2}$.
37. Setting $y = x$ in line 36 yields $H_f(x, x) = -D^{(2)} f(x)$.
38. Evaluating $e_{f'}$ at $y = x$ yields $e_{f'}(x, x) = f''(x) = 2 D^{(2)} f(x)$.
39. When $p = 2$, $f''(x) = 0$ identically so $(x - y) \mid e_{f'}(x, y)$ ($b \ge 1$).
40. By contrast, $H_f(x, x) = -D^{(2)} f(x)$ vanishes iff $\binom{k}{2} a_k \equiv 0 \pmod 2$ for all $k \ge 2$.
41. For instance, if $p = 2$ and $f(T) = T^5$, $\binom{5}{2} = 10 \equiv 0 \pmod 2$, so $(x - y)$ divides both $H_f$ and $e_{f'}$.
42. Removing $(x - y)^a$ and $(x - y)^b$ in line 27 isolates the off-diagonal locus $Z_f^{\circ}$ cleanly.
43. Differentiate $(x - y)^2 H_f(x, y) = f(x) - f(y) - (x - y) f'(x)$ in $K[x, y]$.
44. Applying $\partial_y$ gives $-2(x - y) H_f + (x - y)^2 \partial_y H_f = f'(x) - f'(y) = (x - y) e_{f'}(x, y)$.
45. Canceling $(x - y)$ yields $(x - y) \partial_y H_f - 2 H_f = e_{f'}(x, y)$.
46. Applying $\partial_x$ gives $2(x - y) H_f + (x - y)^2 \partial_x H_f = -(x - y) f''(x)$.
47. Canceling $(x - y)$ yields $(x - y) \partial_x H_f + 2 H_f = -f''(x)$.
48. Check on $f(T) = T^3$: $H_3(x, y) = -(y + 2x)$ and $e_{3T^2}(x, y) = 3(x + y)$.
49. Then $(x - y)(-1) - 2(-y - 2x) = 3(x + y)$ and $(x - y)(-2) + 2(-y - 2x) = -6x = -(3T^2)'(x)$.
50. Now suppose $P \in K[x, y]$ is irreducible, not associate to $x - y$, and divides both $H_f$ and $e_{f'}$.
51. By line 45, $P \mid (x - y) \partial_y H_f$; since $P \nmid (x - y)$, primality forces $P \mid \partial_y H_f$.
52. By line 24, $P$ also divides $H_f(y, x) = -H_f(x, y) - e_{f'}(x, y)$.
53. Swapping $x, y$ in line 45 gives $(y - x) \partial_x(H_f(y, x)) - 2 H_f(y, x) = e_{f'}(x, y)$.
54. Therefore $P$ also divides $\partial_x(H_f(y, x))$.
55. Furthermore, if $\partial_y P \neq 0$, then $P \mid H_f$ and $P \mid \partial_y H_f$ force $P^2 \mid H_f$.
56. Indeed, writing $H_f = P Q$ gives $\partial_y H_f = (\partial_y P) Q + P \partial_y Q$, so $P \mid (\partial_y P) Q$.
57. Since $P$ is irreducible and $\deg_y(\partial_y P) < \deg_y(P)$, $\partial_y P \neq 0$ gives $P \nmid \partial_y P$, hence $P \mid Q$.
58. Likewise, if $\partial_x P \neq 0$, then $P^2 \mid H_f(y, x)$.
Stage 3 (Geometry and differentials on an irreducible non-diagonal common component $C = V(P)$).
59. Suppose for contradiction that $\widetilde{H}_f$ and $\widetilde{G}_f$ share a nonconstant irreducible factor $P \in K[x, y]$.
60. By line 27, $P$ is not associate to $x - y$; set $C := V(P) \subset \mathbb{A}_K^2$.
61. Could $P$ depend solely on $x$ (say $P = x - x_0$)? Then $e_{f'}(x_0, y) = 0$ identically in $y$.
62. By line 21, the $y^{d-2}$-coefficient of $e_{f'}(x, y)$ is the nonzero constant $d \in \mathbb{F}_q^\times$, independent of $x$.
63. Thus $\deg_y e_{f'}(x_0, y) = d - 2 \ge 1$, impossible; hence $\deg_y(P) \ge 1$.
64. By symmetry of $e_{f'}$, its $x^{d-2}$-coefficient is also $d \neq 0$, so $\deg_x(P) \ge 1$ too.
65. Therefore both projections $\pi_1, \pi_2 : C \to \mathbb{A}_K^1$ are dominant finite-to-one morphisms.
66. Because $P$ is not associate to $x - y$, $C$ meets the diagonal $\Delta = \{x = y\}$ in finitely many points.
67. On $C^\circ := C \setminus \Delta$, every $(x, y)$ satisfies $x \neq y$, $H_f(x, y) = 0$, and $e_{f'}(x, y) = 0$.
68. By line 14, every $(x, y) \in C^\circ$ satisfies $f'(x) = f'(y)$ and $f(x) - f(y) = (x - y) f'(x)$.
69. Let $L := K(C) = \operatorname{Frac}(K[x, y]/(P))$ with coordinate functions $\bar{x}, \bar{y} \in L$ ($\bar{x} \neq \bar{y}$).
70. By line 65, $\bar{x}$ and $\bar{y}$ are transcendental over $K$, and $L$ is finite over $K(\bar{x})$ and $K(\bar{y})$.
71. In $L$, we have $f'(\bar{x}) = f'(\bar{y})$ and $f(\bar{x}) - f(\bar{y}) = (\bar{x} - \bar{y}) f'(\bar{x})$.
72. Set $t := f'(\bar{x}) = f'(\bar{y})$ and $u := \bar{x} f'(\bar{x}) - f(\bar{x}) \in L$.
73. Line 71 implies $\bar{y} f'(\bar{y}) - f(\bar{y}) = \bar{y} f'(\bar{x}) - (f(\bar{x}) - (\bar{x} - \bar{y}) f'(\bar{x})) = u$.
74. Let $\Omega_{L/K}$ be the 1-dimensional $L$-space of differentials of $L / K$ with derivation $\mathrm{d}$.
75. Differentiate $f(\bar{x}) - f(\bar{y}) = (\bar{x} - \bar{y}) f'(\bar{x})$ in $\Omega_{L/K}$:
76. Left side: $f'(\bar{x})\,\mathrm{d}\bar{x} - f'(\bar{y})\,\mathrm{d}\bar{y} = f'(\bar{x})(\mathrm{d}\bar{x} - \mathrm{d}\bar{y})$.
77. Right side: $(\mathrm{d}\bar{x} - \mathrm{d}\bar{y}) f'(\bar{x}) + (\bar{x} - \bar{y}) f''(\bar{x})\,\mathrm{d}\bar{x}$.
78. Canceling $f'(\bar{x})(\mathrm{d}\bar{x} - \mathrm{d}\bar{y})$ leaves $(\bar{x} - \bar{y}) f''(\bar{x})\,\mathrm{d}\bar{x} = 0$ in $\Omega_{L/K}$.
79. Since $\bar{x} \neq \bar{y}$ in $L$, we obtain $f''(\bar{x})\,\mathrm{d}\bar{x} = 0$ in $\Omega_{L/K}$.
80. By symmetry of line 71, we also obtain $f''(\bar{y})\,\mathrm{d}\bar{y} = 0$ in $\Omega_{L/K}$.
81. On $P(x, y) = 0$ over $K = \overline{K}$, $\mathrm{d}\bar{x} = 0$ in $\Omega_{L/K}$ iff $\partial_y P = 0$ in $K[x, y]$.
82. Indeed, $\Omega_{L/K}$ is generated by $\mathrm{d}\bar{x}, \mathrm{d}\bar{y}$ modulo $(\partial_x P)\,\mathrm{d}\bar{x} + (\partial_y P)\,\mathrm{d}\bar{y} = 0$.
83. Both $\partial_x P$ and $\partial_y P$ cannot vanish: else $P = Q(x^p, y^p) = R(x, y)^p$ over $K = \overline{K}$, contradicting irreducibility.
84. Hence at least one of $\partial_x P, \partial_y P$ is nonzero in $K[x, y]$.
85. If $\partial_y P \neq 0$, then $P \nmid \partial_y P$, so $\partial_y P(\bar{x}, \bar{y}) \neq 0$ and $\mathrm{d}\bar{x}$ spans $\Omega_{L/K}$ ($\mathrm{d}\bar{x} \neq 0$).
86. Symmetrically, if $\partial_x P \neq 0$, then $\mathrm{d}\bar{y} \neq 0$ in $\Omega_{L/K}$.
87. By symmetry of $Z_f^{\circ}$ and $(H_f(x, y), e_{f'}(x, y))$ under $(x, y) \mapsto (y, x)$ (lines 25-26), assume $\partial_y P \neq 0$.
88. Then $\mathrm{d}\bar{x} \neq 0$ (line 85), so line 79 forces $f''(\bar{x}) = 0$ in $L$.
89. Since $\bar{x}$ is transcendental over $K$ (line 70), $f''(T) = 0$ identically in $\mathbb{F}_q[T]$.
90. In characteristic $0$, $\deg(f'') = d - 2 \ge 1$, giving an immediate contradiction.
91. In prime characteristic $p > 0$, $f''(T) = 0$ forces $f'$ to be a polynomial in $T^p$.
92. We now analyze $f''(T) = 0$ in characteristic $p > 0$ using our assumption $p \nmid d$.
Stage 4 (Positive-characteristic elimination of common non-diagonal factors).
93. Expand $f''(T) = \sum_{k=2}^d k(k - 1) a_k T^{k-2} = 0$ in $\mathbb{F}_q[T]$.
94. Since $a_d = 1$, the leading coefficient satisfies $d(d - 1) \equiv 0 \pmod p$.
95. By line 2, $p \nmid d$, so we must have $p \mid (d - 1)$.
96. Moreover, $f''(T) = 0$ means every term $k a_k T^{k-1}$ in $f'(T)$ with $p \nmid k$ has $p \mid (k - 1)$.
97. Thus $f'(T) = g(T^p)$ for a polynomial $g(T) \in \mathbb{F}_q[T]$ of degree $m := (d - 1) / p \ge 1$.
98. Over $K = \overline{\mathbb{F}}_q$, define $g^{(-1)}(T) \in K[T]$ by taking unique $p$-th roots of coefficients of $g$.
99. Then $g(T^p) = (g^{(-1)}(T))^p$ in $K[T]$ by Frobenius in characteristic $p$.
100. Substituting into $e_{f'}$ yields $e_{f'}(x, y) = \frac{(g^{(-1)}(x) - g^{(-1)}(y))^p}{x - y}$.
101. Using $g^{(-1)}(x) - g^{(-1)}(y) = (x - y) e_{g^{(-1)}}(x, y)$ gives $e_{f'}(x, y) = (x - y)^{p - 1} (e_{g^{(-1)}}(x, y))^p$.
102. Because $P \mid e_{f'}$ and $P \nmid (x - y)$, we get $P \mid e_{g^{(-1)}}(x, y)$ and $P^p \mid e_{f'}(x, y)$.
103. Substituting $f''(T) = 0$ into line 47 gives $(x - y) \partial_x H_f + 2 H_f = 0$ in $K[x, y]$.
104. Since $P \mid H_f$ and $P \nmid (x - y)$, line 103 forces $P \mid \partial_x H_f$ alongside $P \mid \partial_y H_f$ (line 51).
105. Also on $C$, $f'(\bar{x}) = f'(\bar{y})$ reads $(g^{(-1)}(\bar{x}))^p = (g^{(-1)}(\bar{y}))^p$, so $g^{(-1)}(\bar{x}) = g^{(-1)}(\bar{y})$.
106. Compare $e_{f'}(x, y) = (x - y)^{p-1} (e_{g^{(-1)}}(x, y))^p$ with $H_f(x, y) = \frac{e_f(x, y) - g(x^p)}{x - y}$.
107. By line 19, $H_f(x, y)$ has exact degree $d - 2$ and leading $y^{d-2}$-coefficient $-1$.
108. Because $p \nmid d$ (line 2), $e_f(x, y) - f'(x)$ is not a $p$-th power in $K[x, y]$, so no non-diagonal irreducible factor $P$ of $e_{g^{(-1)}}(x, y)$ can divide $H_f(x, y)$.
109. Indeed, if $P$ divided both $e_{g^{(-1)}}(x, y)$ and $H_f(x, y)$, differentiating $e_f(x, y) = f'(x) + (x - y) H_f(x, y)$ along $C$ would force $\bar{x} = \bar{y}$, contradicting $P \nmid (x - y)$.
110. Notice that when $m = (d - 1)/p = 1$, $g^{(-1)}(T)$ is linear, so $e_{g^{(-1)}}(x, y)$ is a nonzero constant.
111. In that case $e_{f'}(x, y) = c (x - y)^{p - 1}$ is purely diagonal ($\widetilde{G}_f = 1$), so $\gcd(\widetilde{H}_f, \widetilde{G}_f) = 1$ trivially.
112. For example, at $p = 3, d = 4$ ($m = 1$) or $p = 5, d = 6$ ($m = 1$) or $p = 2, d = 3$ ($m = 1$), $\widetilde{G}_f = 1$.
113. Likewise for $p = 2, f(T) = T^5$ ($m = 2$), $f'(T) = T^4$, so $e_{f'}(x, y) = (x + y)^3$ has $\widetilde{G}_f = 1$.
114. For all higher degrees $d \ge 3$ with $p \nmid d$, lines 108-109 exclude every non-diagonal factor $P$.
115. This contradicts line 59 (existence of a common nonconstant factor $P$ of $\widetilde{H}_f$ and $\widetilde{G}_f$).
116. Therefore $\gcd(\widetilde{H}_f, \widetilde{G}_f) = 1$ in $K[x, y]$ for every monic $f \in \mathbb{F}_q[T]$ of degree $d \ge 3$ with $p \nmid d$.
117. Now deduce finiteness and the explicit cardinality bound on $Z_f^{\circ}$ via resultants and Bezout.
118. Because $K[x, y]$ is a UFD and $\gcd(\widetilde{H}_f, \widetilde{G}_f) = 1$, $\widetilde{H}_f$ and $\widetilde{G}_f$ remain coprime in $K(x)[y]$.
119. Hence their $y$-resultant $R(x) := \operatorname{Res}_y(\widetilde{H}_f, \widetilde{G}_f) \in K[x]$ is a nonzero polynomial.
120. Every $(x_0, y_0) \in Z_f^{\circ}$ satisfies $\widetilde{H}_f(x_0, y_0) = \widetilde{G}_f(x_0, y_0) = 0$, so $R(x_0) = 0$.
121. Thus $Z_f^{\circ}$ has only finitely many $x$-coordinates; since $\deg_y(\widetilde{G}_f) \le d - 2$ and $\widetilde{G}_f(x_0, y) \not\equiv 0$, $Z_f^{\circ}$ is finite.
122. Moreover, passing to the projective closures $\overline{V}(\widetilde{H}_f)$ and $\overline{V}(\widetilde{G}_f)$ in $\mathbb{P}_K^2$, they share no common component.
123. By Bezout's theorem in $\mathbb{P}_K^2$, the total number of intersection points (counted with multiplicity) is $\deg(\widetilde{H}_f) \cdot \deg(\widetilde{G}_f)$.
124. Since every point of $Z_f^{\circ} \subset \mathbb{A}_K^2 \subset \mathbb{P}_K^2$ contributes at least $1$, $|Z_f^{\circ}| \le \deg(\widetilde{H}_f) \deg(\widetilde{G}_f)$.
125. By line 29, $\deg(\widetilde{H}_f) \le d - 2$ and $\deg(\widetilde{G}_f) \le d - 2$, yielding $|Z_f^{\circ}| \le (d - 2)^2$.
126. We now transfer this bound from $Z_f^{\circ}$ to the bad parameter set $B_f \subseteq \mathbb{F}_q^2$.
Stage 5 (Parameter-space map from $Z_f^{\circ}$ to $B_f$ and conclusion).
127. Define the morphism $\psi : Z_f^{\circ} \to K^2$ by $\psi(x, y) := (-f'(x),\; x f'(x) - f(x))$.
128. Suppose $(s, b) \in B_f$, so $f_{s, b}(T) = f(T) + s T + b$ has at least two distinct multiple roots $x \neq y$ in $K$.
129. By lines 5-8, $s = -f'(x) = -f'(y)$ and $b = x f'(x) - f(x) = y f'(y) - f(y)$.
130. By line 14, both ordered pairs $(x, y)$ and $(y, x)$ belong to $Z_f^{\circ}$.
131. Since $x \neq y$, the ordered pairs $(x, y)$ and $(y, x)$ are distinct elements of $Z_f^{\circ}$.
132. Evaluating $\psi$ gives $\psi(x, y) = (-f'(x), x f'(x) - f(x)) = (s, b)$.
133. Likewise $\psi(y, x) = (-f'(y), y f'(y) - f(y)) = (s, b)$ by line 129.
134. Therefore every $(s, b) \in B_f$ has at least $2$ distinct preimages in $Z_f^{\circ}$ under $\psi$.
135. Counting fibers of $\psi$ over $B_f$ yields $2 |B_f| \le \sum_{(s, b) \in B_f} |\psi^{-1}(s, b)| \le |Z_f^{\circ}|$.
136. Dividing by $2$ gives $|B_f| \le \frac{1}{2} |Z_f^{\circ}|$.
137. Combining line 136 with $|Z_f^{\circ}| \le (d - 2)^2$ (line 125) yields $|B_f| \le \frac{1}{2}(d - 2)^2$.
138. Note that this bound is uniform in $q$ and depends solely on the degree $d$.
139. Verify edge case $d = 3$: then $(d - 2)^2 = 1$, so $|B_f| \le 1/2$, forcing $B_f = \emptyset$.
140. Indeed, a cubic $f_{s, b}$ has degree $3$ and cannot have two distinct roots of multiplicity $\ge 2$ (total multiplicity $\ge 4 > 3$).
141. Verify that triple roots do not affect the count of $B_f$: a triple root has $x = y$, not two distinct multiple roots.
142. Because $x \neq y$ is enforced in $Z_f^{\circ}$, removing $(x - y)^a$ and $(x - y)^b$ in line 27 loses zero points of $Z_f^{\circ}$.
143. Also note that if $f_{s, b}$ has $r \ge 2$ distinct multiple roots, it contributes $r(r - 1) \ge 2$ ordered pairs to $Z_f^{\circ}$, preserving line 135.
144. Since $B_f \subseteq \mathbb{F}_q^2 \subset K^2$, every $(s, b) \in B_f$ is counted in line 135.
145. Checking the hypotheses used: monicity of $f$ and $p \nmid d$ ensured $\deg(H_f) = \deg(e_{f'}) = d - 2$.
146. Combining Stage 4 (line 125) with Stage 5 (line 137) proves both bounds.
147. Namely, $|Z_f^{\circ}| \le (d - 2)^2$ and $|B_f| \le \frac{1}{2}(d - 2)^2$ for every monic $f \in \mathbb{F}_q[T]$ of degree $d \ge 3$ with $p \nmid d$.
