+++
title = "Characterization of infinitesimal generators of strongly continuous contraction semigroups"
kind = "claim"
+++

## Statement

Let $X$ be a real or complex Banach space and let $A : D(A) \subseteq X \to X$ be a linear operator. Then $(A, D(A))$ is the infinitesimal generator of a (unique) strongly continuous ($C_0$) contraction semigroup $(T(t))_{t \ge 0}$ on $X$ if and only if: (i) $D(A)$ is dense in $X$, (ii) $A$ is closed, and (iii) for every real $\lambda > 0$, $\lambda I - A : D(A) \to X$ is bijective with $(\lambda I - A)^{-1} \in \mathcal{B}(X)$ and $\|(\lambda I - A)^{-1}\| \le \lambda^{-1}$.

## Proof

Stage 1 (Necessity: generator density, closedness, and resolvent estimate).
1. Assume $(T(t))_{t \ge 0}$ is a $C_0$ contraction semigroup on a real or complex Banach space $X$, with generator $(A, D(A))$.
2. Thus $T(0) = I$, $T(s+t) = T(s)T(t)$, $\|T(t)\| \le 1$, and $t \mapsto T(t)x$ is norm-continuous on $[0, \infty)$.
3. Because $t \mapsto T(t)x$ is norm-continuous on $[a, b]$, its Banach Riemann integral $\int_a^b T(s)x\,\mathrm{d}s$ exists.
4. Fix $x \in X$ and $h > 0$, and define $x_h := \frac{1}{h} \int_0^h T(s)x\,\mathrm{d}s \in X$.
5. Applying bounded $T(t)$ inside Riemann sums gives $T(t) x_h = \frac{1}{h} \int_t^{t+h} T(u)x\,\mathrm{d}u$.
6. Hence $\frac{T(t) x_h - x_h}{t} = \frac{1}{h}\left(\frac{1}{t}\int_h^{h+t} T(u)x\,\mathrm{d}u - \frac{1}{t}\int_0^t T(u)x\,\mathrm{d}u\right)$.
7. By continuity of $u \mapsto T(u)x$ at $h$ and $0$, letting $t \downarrow 0$ yields $x_h \in D(A)$ with $A x_h = \frac{T(h)x - x}{h}$.
8. Also $\|x_h - x\| \le \sup_{0 \le s \le h} \|T(s)x - x\| \to 0$ as $h \downarrow 0$, so $D(A)$ is dense in $X$.
9. Next verify that for $y \in D(A)$, $s \mapsto T(s)y$ is $C^1$ on $[0, \infty)$ with derivative $T(s)Ay = AT(s)y$.
10. For $s \ge 0$ and $h > 0$, $\frac{T(s+h)y - T(s)y}{h} = T(s)\frac{T(h)y - y}{h} \to T(s)Ay$, so $T(s)y \in D(A)$ and $AT(s)y = T(s)Ay$.
11. For $s > 0$ and $0 < h < s$, $\frac{T(s)y - T(s-h)y}{h} - T(s)Ay = T(s-h)\left(\frac{T(h)y - y}{h} - Ay\right) + (T(s-h) - T(s))Ay$.
12. Since $\|T(s-h)\| \le 1$ and $u \mapsto T(u)Ay$ is continuous at $s$, both terms tend to $0$ as $h \downarrow 0$.
13. Thus $s \mapsto T(s)y$ is $C^1$ on $(0, \infty)$ and right-$C^1$ at $0$ with derivative $T(s)Ay$.
14. Integrating over $[0, t]$ (verified against every $\ell \in X^*$) gives $T(t)y - y = \int_0^t T(s)Ay\,\mathrm{d}s$.
15. To show $A$ is closed, let $y_n \in D(A)$ satisfy $y_n \to y$ and $Ay_n \to z$ in $X$.
16. Passing $T(t)y_n - y_n = \int_0^t T(s)Ay_n\,\mathrm{d}s$ to $n \to \infty$ (using $\|T(s)\| \le 1$) yields $T(t)y - y = \int_0^t T(s)z\,\mathrm{d}s$.
17. Dividing by $t > 0$ and letting $t \downarrow 0$ yields $\lim_{t \downarrow 0} \frac{T(t)y - y}{t} = z$, so $y \in D(A)$ and $Ay = z$.
18. Now fix real $\lambda > 0$ and set $R_\lambda x := \int_0^\infty e^{-\lambda t} T(t)x\,\mathrm{d}t := \lim_{N \to \infty} \int_0^N e^{-\lambda t} T(t)x\,\mathrm{d}t$.
19. Since $\|e^{-\lambda t} T(t)x\| \le e^{-\lambda t}\|x\|$, the partial integrals are Cauchy, so $R_\lambda x$ exists with $\|R_\lambda x\| \le \lambda^{-1}\|x\|$.
20. Thus $R_\lambda \in \mathcal{B}(X)$ satisfies $\|R_\lambda\| \le \lambda^{-1}$.
21. For $x \in X$ and $h > 0$, $\frac{T(h) - I}{h} R_\lambda x = \frac{e^{\lambda h} - 1}{h} \int_h^\infty e^{-\lambda u} T(u)x\,\mathrm{d}u - \frac{1}{h} \int_0^h e^{-\lambda u} T(u)x\,\mathrm{d}u$.
22. As $h \downarrow 0$, $\frac{e^{\lambda h}-1}{h} \to \lambda$, $\int_h^\infty e^{-\lambda u} T(u)x\,\mathrm{d}u \to R_\lambda x$, and $\frac{1}{h}\int_0^h e^{-\lambda u} T(u)x\,\mathrm{d}u \to x$.
23. Hence $R_\lambda x \in D(A)$ and $A R_\lambda x = \lambda R_\lambda x - x$, i.e. $(\lambda I - A) R_\lambda x = x$ for all $x \in X$.
24. For $y \in D(A)$, closedness of $A$ commutes with Riemann sums on $[0, N]$ and with $N \to \infty$ since $A T(t)y = T(t)Ay$.
25. Thus $A R_\lambda y = R_\lambda Ay$, so $R_\lambda(\lambda I - A)y = (\lambda I - A)R_\lambda y = y$ for all $y \in D(A)$.
26. Therefore $\lambda I - A : D(A) \to X$ is bijective with $(\lambda I - A)^{-1} = R_\lambda$ and $\|(\lambda I - A)^{-1}\| \le \lambda^{-1}$.
27. This completes necessity; we now prove sufficiency and uniqueness.
Stage 2 (Sufficiency: resolvent identities and bounded approximants $A_\lambda$).
28. Assume $(A, D(A))$ is closed and densely defined, and for all $\lambda > 0$, $R(\lambda) := (\lambda I - A)^{-1} \in \mathcal{B}(X)$ has $\|\lambda R(\lambda)\| \le 1$.
29. First verify the resolvent identity $R(\lambda) - R(\mu) = (\mu - \lambda) R(\lambda) R(\mu)$ for all $\lambda, \mu > 0$.
30. Indeed, $(\lambda I - A)(R(\lambda) - R(\mu)) = I - (\lambda I - A)R(\mu) = (\mu - \lambda) R(\mu)$; apply $R(\lambda)$ on the left.
31. In particular, $R(\lambda) R(\mu) = R(\mu) R(\lambda)$ for all $\lambda, \mu > 0$.
32. For every $y \in D(A)$, $R(\lambda) Ay = \lambda R(\lambda) y - y = A R(\lambda) y$ since $R(\lambda)(\lambda I - A)y = y$.
33. Next prove $\lim_{\lambda \to \infty} \lambda R(\lambda) x = x$ for every $x \in X$.
34. For $y \in D(A)$, line 32 gives $\|\lambda R(\lambda) y - y\| = \|R(\lambda) Ay\| \le \lambda^{-1} \|Ay\| \to 0$ as $\lambda \to \infty$.
35. For general $x \in X$ and $\varepsilon > 0$, pick $y \in D(A)$ with $\|x - y\| < \varepsilon / 3$ by density.
36. Using $\|\lambda R(\lambda)\| \le 1$, $\|\lambda R(\lambda)x - x\| \le \|\lambda R(\lambda)(x-y)\| + \|\lambda R(\lambda)y - y\| + \|y-x\| \le 2\|x-y\| + \lambda^{-1}\|Ay\|$.
37. Taking $\lambda > 3\|Ay\|/\varepsilon$ gives $\|\lambda R(\lambda)x - x\| < \varepsilon$, proving $\lambda R(\lambda)x \to x$ on $X$.
38. For each $\lambda > 0$, define $A_\lambda := \lambda A R(\lambda) = \lambda^2 R(\lambda) - \lambda I \in \mathcal{B}(X)$.
39. The second equality holds because $A R(\lambda) = \lambda R(\lambda) - I$ on $X$.
40. By line 31, $A_\lambda$ and $A_\mu$ commute for all $\lambda, \mu > 0$.
41. For every $y \in D(A)$, line 32 yields $A_\lambda y = \lambda A R(\lambda) y = \lambda R(\lambda) Ay$.
42. Applying line 37 to $x = Ay$ gives $\lim_{\lambda \to \infty} A_\lambda y = Ay$ for every $y \in D(A)$.
43. Define the norm-continuous semigroup $T_\lambda(t) := e^{t A_\lambda} = \sum_{k=0}^\infty \frac{t^k}{k!} A_\lambda^k \in \mathcal{B}(X)$ ($t \ge 0$).
44. Since $A_\lambda \in \mathcal{B}(X)$, this series converges in operator norm for all $t$, with $T_\lambda(0) = I$ and $T_\lambda(s+t) = T_\lambda(s)T_\lambda(t)$.
45. Moreover, $t \mapsto T_\lambda(t)$ is norm-$C^1$ with $\frac{\mathrm{d}}{\mathrm{d}t} T_\lambda(t) = A_\lambda T_\lambda(t) = T_\lambda(t) A_\lambda$.
46. Since $-\lambda I$ commutes with $\lambda^2 R(\lambda)$, line 38 gives $T_\lambda(t) = e^{-\lambda t} \exp(t \lambda^2 R(\lambda))$.
47. Expanding $\exp(t \lambda^2 R(\lambda)) = \sum_{k=0}^\infty \frac{(t \lambda^2)^k}{k!} R(\lambda)^k$ and using $\|R(\lambda)^k\| \le \lambda^{-k}$:
48. We obtain $\|T_\lambda(t)\| \le e^{-\lambda t} \sum_{k=0}^\infty \frac{(t \lambda^2)^k}{k!} \lambda^{-k} = e^{-\lambda t} e^{\lambda t} = 1$ for all $t \ge 0$.
49. Because $A_\lambda$ commutes with $A_\mu$ (line 40), every $A_\lambda^k$ commutes with $A_\mu$ and $A_\mu^m$.
50. Passing the norm-convergent series to the limit shows $T_\lambda(t)$ commutes with $A_\mu$ and $T_\mu(s)$ for all $\lambda, \mu > 0$, $s, t \ge 0$.
Stage 3 (Difference estimate and uniform convergence of $T_\lambda(t)$ on compact intervals).
51. Fix $\lambda, \mu > 0$, $t > 0$, and $y \in D(A)$, and set $\phi(s) := T_\mu(t - s) T_\lambda(s) y$ on $[0, t]$.
52. Since $T_\mu(t - s)$ and $T_\lambda(s)$ are norm-$C^1$ into $\mathcal{B}(X)$, $\phi \in C^1([0, t]; X)$.
53. Differentiating gives $\phi'(s) = -T_\mu(t - s) A_\mu T_\lambda(s) y + T_\mu(t - s) T_\lambda(s) A_\lambda y$.
54. Using $A_\mu T_\lambda(s) = T_\lambda(s) A_\mu$ (line 50), $\phi'(s) = T_\mu(t - s) T_\lambda(s) (A_\lambda y - A_\mu y)$.
55. Note $\phi(t) = T_\lambda(t) y$ and $\phi(0) = T_\mu(t) y$.
56. Integrating $\phi'$ over $[0, t]$ yields $T_\lambda(t) y - T_\mu(t) y = \int_0^t T_\mu(t - s) T_\lambda(s)(A_\lambda y - A_\mu y)\,\mathrm{d}s$.
57. Taking norms and applying $\|T_\mu(t - s)\| \le 1$ and $\|T_\lambda(s)\| \le 1$ (line 48) gives:
58. $\|T_\lambda(t) y - T_\mu(t) y\| \le \int_0^t \|A_\lambda y - A_\mu y\|\,\mathrm{d}s = t \|A_\lambda y - A_\mu y\|$.
59. At $t = 0$, both sides equal $0$, so line 58 holds for all $t \ge 0$ and $y \in D(A)$.
60. Fix $t_0 > 0$ and $y \in D(A)$. By line 42, $(A_\lambda y)$ converges to $Ay$ as $\lambda \to \infty$, hence is Cauchy.
61. By line 58, $\sup_{0 \le t \le t_0} \|T_\lambda(t) y - T_\mu(t) y\| \le t_0 \|A_\lambda y - A_\mu y\| \to 0$ as $\lambda, \mu \to \infty$.
62. Since $X$ is complete, $T(t)y := \lim_{\lambda \to \infty} T_\lambda(t) y$ exists uniformly for $t \in [0, t_0]$.
63. Now extend uniform convergence to all $x \in X$ via density of $D(A)$ and $\|T_\lambda(t)\| \le 1$.
64. Fix $x \in X$, $t_0 > 0$, and $\varepsilon > 0$. Pick $y \in D(A)$ with $\|x - y\| < \varepsilon / 3$.
65. By line 61, pick $\Lambda > 0$ such that $t_0 \|A_\lambda y - A_\mu y\| < \varepsilon / 3$ for all $\lambda, \mu \ge \Lambda$.
66. Then for $t \in [0, t_0]$ and $\lambda, \mu \ge \Lambda$, $\|T_\lambda(t)x - T_\mu(t)x\| \le 2\|x - y\| + \|T_\lambda(t)y - T_\mu(t)y\| < \varepsilon$.
67. Hence $(T_\lambda(t)x)$ is uniformly Cauchy on $[0, t_0]$ as $\lambda \to \infty$.
68. Define $T(t)x := \lim_{\lambda \to \infty} T_\lambda(t)x$ for all $t \ge 0$ and $x \in X$.
69. Linearity of $T(t)$ follows immediately from linearity of $T_\lambda(t)$.
70. Contraction bound: $\|T(t)x\| = \lim_{\lambda \to \infty} \|T_\lambda(t)x\| \le \|x\|$, so $\|T(t)\| \le 1$.
71. Identity at $0$: $T(0)x = \lim_{\lambda \to \infty} T_\lambda(0)x = x$, so $T(0) = I$.
72. Strong continuity: for fixed $x \in X$ and $t_0 > 0$, $t \mapsto T_\lambda(t)x$ is continuous on $[0, t_0]$ (line 45).
73. Since $T_\lambda(t)x \to T(t)x$ uniformly on $[0, t_0]$, $t \mapsto T(t)x$ is continuous on $[0, t_0]$, hence on $[0, \infty)$.
74. Semigroup law: for $s, t \ge 0$ and $x \in X$, $T_\lambda(s+t)x - T(s)T(t)x = T_\lambda(s)(T_\lambda(t)x - T(t)x) + (T_\lambda(s) - T(s))T(t)x$.
75. Taking norms gives $\|T_\lambda(s+t)x - T(s)T(t)x\| \le \|T_\lambda(t)x - T(t)x\| + \|(T_\lambda(s) - T(s))T(t)x\|$.
76. Both terms vanish as $\lambda \to \infty$ by line 68, so $T(s+t)x = T(s)T(t)x$.
77. Thus $(T(t))_{t \ge 0}$ is a $C_0$ contraction semigroup on $X$.
78. Let $(B, D(B))$ denote the infinitesimal generator of $(T(t))_{t \ge 0}$.
79. By Stage 1 (line 26) applied to $(T(t))_{t \ge 0}$, $\lambda I - B : D(B) \to X$ is bijective for every $\lambda > 0$.
80. In particular, at $\lambda = 1$, $I - B : D(B) \to X$ is injective.
81. It remains to prove $D(B) = D(A)$, $B = A$, and uniqueness of $(T(t))_{t \ge 0}$.
Stage 4 (Proving $A \subseteq B$ and $B = A$ via resolvent bijectivity).
82. Fix $y \in D(A)$ and $t > 0$. By line 45, $\frac{\mathrm{d}}{\mathrm{d}s}(T_\lambda(s)y) = T_\lambda(s) A_\lambda y$ on $[0, t]$.
83. Integrating over $[0, t]$ yields $T_\lambda(t)y - y = \int_0^t T_\lambda(s) A_\lambda y\,\mathrm{d}s$ for every $\lambda > 0$.
84. We show $T_\lambda(s) A_\lambda y \to T(s) Ay$ uniformly for $s \in [0, t]$ as $\lambda \to \infty$.
85. Write $T_\lambda(s) A_\lambda y - T(s) Ay = T_\lambda(s)(A_\lambda y - Ay) + (T_\lambda(s) - T(s))Ay$.
86. Since $\|T_\lambda(s)\| \le 1$, $\|T_\lambda(s) A_\lambda y - T(s) Ay\| \le \|A_\lambda y - Ay\| + \sup_{0 \le u \le t} \|(T_\lambda(u) - T(u))Ay\|$.
87. The first term tends to $0$ by line 42 ($y \in D(A)$).
88. The second term tends to $0$ by line 67 applied to $x = Ay$ on $[0, t]$.
89. Thus $T_\lambda(s) A_\lambda y \to T(s) Ay$ uniformly on $[0, t]$.
90. Uniform convergence of continuous Banach-valued maps commutes with Riemann integration on $[0, t]$:
91. $\lim_{\lambda \to \infty} \int_0^t T_\lambda(s) A_\lambda y\,\mathrm{d}s = \int_0^t T(s) Ay\,\mathrm{d}s$.
92. Meanwhile, $T_\lambda(t)y - y \to T(t)y - y$ by line 68.
93. Hence $T(t)y - y = \int_0^t T(s) Ay\,\mathrm{d}s$ for every $y \in D(A)$ and $t > 0$.
94. Dividing by $t > 0$ gives $\frac{T(t)y - y}{t} - Ay = \frac{1}{t} \int_0^t (T(s)Ay - Ay)\,\mathrm{d}s$.
95. Taking norms yields $\left\|\frac{T(t)y - y}{t} - Ay\right\| \le \sup_{0 \le s \le t} \|T(s)Ay - Ay\|$.
96. By strong continuity of $T$ at $0$ (line 73), the right-hand side tends to $0$ as $t \downarrow 0$.
97. Hence $y \in D(B)$ and $By = Ay$ for every $y \in D(A)$, so $D(A) \subseteq D(B)$ and $B|_{D(A)} = A$.
98. To prove $D(B) \subseteq D(A)$, let $z \in D(B)$ and set $w := (I - B)z \in X$.
99. By hypothesis on $A$ at $\lambda = 1$ (line 28), $I - A : D(A) \to X$ is surjective.
100. Choose $y \in D(A)$ such that $(I - A)y = w$.
101. Since $y \in D(A) \subseteq D(B)$ and $By = Ay$ (line 97), $(I - B)y = (I - A)y = w = (I - B)z$.
102. Thus $(I - B)(y - z) = 0$ with $y - z \in D(B)$.
103. By injectivity of $I - B$ (line 80), $y - z = 0$, so $z = y \in D(A)$.
104. Therefore $D(B) = D(A)$ and $B = A$.
105. Also note that $T(t)$ commutes with $R(\lambda)$ for all $t \ge 0, \lambda > 0$ (passing $T_\mu(t) R(\lambda) = R(\lambda) T_\mu(t)$ to $\mu \to \infty$).
106. Next prove uniqueness: suppose $(S(t))_{t \ge 0}$ is another $C_0$ contraction semigroup with generator $(A, D(A))$.
107. Fix $t > 0$ and $y \in D(A)$, and define $\psi(s) := S(t - s) T(s) y$ for $s \in [0, t]$.
108. By line 10 applied to $T$, $T(s)y \in D(A)$ with $A T(s)y = T(s)Ay$ for every $s \in [0, t]$.
109. Fix $s \in (0, t)$ and small $h \neq 0$ with $s + h \in (0, t)$.
110. Write $\frac{\psi(s+h) - \psi(s)}{h} = S(t - s - h)\frac{T(s+h)y - T(s)y}{h} + \frac{S(t - s - h) - S(t - s)}{h} T(s)y$.
111. In the first term, $v_h := \frac{T(s+h)y - T(s)y}{h} \to v := T(s)Ay$ as $h \to 0$ (line 13).
112. Since $\|S(t-s-h)(v_h - v)\| \le \|v_h - v\|$ and $S(t-s-h)v \to S(t-s)v$, the first term tends to $S(t-s)T(s)Ay$.
113. In the second term, since $T(s)y \in D(A)$ and $A$ generates $S$, line 13 for $S$ at $u = t - s > 0$ gives limit $-S(t-s)AT(s)y$.
114. Because $AT(s)y = T(s)Ay$ (line 108), both limits cancel: $\psi'(s) = 0$ for all $s \in (0, t)$.
115. Also $\psi$ is continuous on $[0, t]$: $\|\psi(s_1) - \psi(s_2)\| \le \|T(s_1)y - T(s_2)y\| + \|(S(t-s_1) - S(t-s_2))T(s_2)y\| \to 0$.
Stage 5 (Completing uniqueness via continuous functionals and checking edge cases).
116. Let $\ell \in X^*$ be any bounded linear functional on $X$.
117. Define the scalar function $g_\ell(s) := \ell(\psi(s))$ on $[0, t]$.
118. By continuity of $\ell$ and line 115, $g_\ell$ is continuous on $[0, t]$.
119. By linearity and continuity of $\ell$ with line 114, $g_\ell$ is differentiable on $(0, t)$ with $g'_\ell(s) = \ell(\psi'(s)) = 0$.
120. By the scalar mean value theorem (on real and imaginary parts if $X$ is complex), $g_\ell$ is constant on $[0, t]$.
121. Hence $\ell(\psi(t) - \psi(0)) = g_\ell(t) - g_\ell(0) = 0$ for every $\ell \in X^*$.
122. By the Hahn-Banach theorem, $\ell(v) = 0$ for all $\ell \in X^*$ forces $v = 0$.
123. Thus $\psi(t) = \psi(0)$, i.e. $T(t)y = S(t)y$ for every $y \in D(A)$ and $t > 0$.
124. At $t = 0$, $T(0) = I = S(0)$ trivially.
125. For any $x \in X$ and $t \ge 0$, pick $y_n \in D(A)$ with $y_n \to x$ by density of $D(A)$.
126. Boundedness of $T(t)$ and $S(t)$ yields $T(t)x = \lim T(t)y_n = \lim S(t)y_n = S(t)x$.
127. Therefore $S(t) = T(t)$ for all $t \ge 0$, proving uniqueness.
128. Check the trivial space $X = \{0\}$: every axiom holds vacuously with $D(A) = \{0\}$, $T(t) = 0$, $R(\lambda) = 0$.
129. Check that real $\lambda > 0$ suffices for both real and complex Banach spaces $X$.
130. Indeed, Stages 2-4 used strictly real $\lambda, \mu > 0$, real exponentials $e^{-\lambda t}$, and real integrals on $[0, t]$.
131. In Stage 1 (lines 18-26), $\int_0^\infty e^{-\lambda t} T(t)x\,\mathrm{d}t$ converged purely from real $\lambda > 0$ and $\|T(t)\| \le 1$.
132. Also note in line 28 that existence of $R(\lambda) \in \mathcal{B}(X)$ already forces $A$ to be closed.
133. Indeed, if $y_n \in D(A)$, $y_n \to y$, $Ay_n \to z$, then $(\lambda I - A)y_n \to \lambda y - z$.
134. Applying bounded $R(\lambda)$ gives $y_n = R(\lambda)(\lambda I - A)y_n \to R(\lambda)(\lambda y - z)$, so $y = R(\lambda)(\lambda y - z) \in D(A)$ and $Ay = z$.
135. Verify Stage 1 line 14 directly via functionals: for any $\ell \in X^*$, $\frac{\mathrm{d}}{\mathrm{d}s} \ell(T(s)y) = \ell(T(s)Ay)$.
136. Integrating $\ell(T(s)Ay)$ over $[0, t]$ yields $\ell(T(t)y - y) = \int_0^t \ell(T(s)Ay)\,\mathrm{d}s = \ell(\int_0^t T(s)Ay\,\mathrm{d}s)$.
137. By Hahn-Banach, this proves $T(t)y - y = \int_0^t T(s)Ay\,\mathrm{d}s$ rigorously in $X$.
138. Verify Stage 1 line 24 in detail: for $y \in D(A)$, the $k$-th Riemann sum $S_k = \sum_j e^{-\lambda t_j} T(t_j)y \Delta t_j$ lies in $D(A)$.
139. By line 10, $A S_k = \sum_j e^{-\lambda t_j} T(t_j) Ay \Delta t_j$, which converges to $\int_0^N e^{-\lambda t} T(t) Ay\,\mathrm{d}t$.
140. Closedness of $A$ (line 17) forces $\int_0^N e^{-\lambda t} T(t)y\,\mathrm{d}t \in D(A)$ with $A \int_0^N e^{-\lambda t} T(t)y\,\mathrm{d}t = \int_0^N e^{-\lambda t} T(t) Ay\,\mathrm{d}t$.
141. Passing $N \to \infty$ and invoking closedness of $A$ once more gives $R_\lambda y \in D(A)$ and $A R_\lambda y = R_\lambda Ay$.
142. Verify Stage 3 line 56 via functionals as well: for $\ell \in X^*$, $\ell(\phi(t)) - \ell(\phi(0)) = \int_0^t \ell(\phi'(s))\,\mathrm{d}s = \ell(\int_0^t \phi'(s)\,\mathrm{d}s)$.
143. By Hahn-Banach, $T_\lambda(t)y - T_\mu(t)y = \int_0^t \phi'(s)\,\mathrm{d}s$, validating line 56 with zero gaps.
144. Verify Stage 3 never assumed norm convergence $T_\lambda(t) \to T(t)$, only strong convergence uniform on $[0, t_0]$.
145. Combining Stage 1 (lines 8, 17, 26) with Stages 2-5 (lines 77, 104, 127) completes the characterization.
146. Thus $(A, D(A))$ generates a unique $C_0$ contraction semigroup iff $D(A)$ is dense, $A$ is closed, and $(0, \infty) \subseteq \rho(A)$ with $\|(\lambda I - A)^{-1}\| \le \lambda^{-1}$.
