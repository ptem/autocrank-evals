+++
title = "Almost sure and L^1 convergence of integrable subadditive cocycles over ergodic systems"
kind = "claim"
+++

## Statement

Let $(\Omega, \mathcal{F}, \mathbb{P}, T)$ be an ergodic measure-preserving probability dynamical system, and let $\{g_n\}_{n=1}^\infty \subset L^1(\mathbb{P})$ be a subadditive sequence: $g_{m+n}(\omega) \le g_m(\omega) + g_n(T^m \omega)$ almost surely for all $m, n \ge 1$. Set $\gamma := \inf_{n \ge 1} \frac{1}{n} \mathbb{E}[g_n] \in [-\infty, \infty)$. Then $\lim_{n \to \infty} \frac{g_n(\omega)}{n} = \gamma$ almost surely, and if $\gamma > -\infty$, then $\frac{g_n}{n} \to \gamma$ in $L^1(\mathbb{P})$ as well.

## Proof

Stage 1 (Subadditive expectations, convergence of $\mathbb{E}[g_n]/n$, and reduction to $h_n \le 0$).
1. Let $(\Omega, \mathcal{F}, \mathbb{P}, T)$ be an ergodic measure-preserving probability dynamical system.
2. Let $\{g_n\}_{n=1}^\infty \subset L^1(\mathbb{P})$ satisfy subadditivity: $g_{m+n}(\omega) \le g_m(\omega) + g_n(T^m \omega)$ a.s. for all $m, n \ge 1$.
3. Set $a_n := \mathbb{E}[g_n] \in \mathbb{R}$ and $\gamma := \inf_{n \ge 1} \frac{a_n}{n} \in [-\infty, \infty)$.
4. First prove $\lim_{n \to \infty} \frac{a_n}{n} = \gamma$:
5. By $T$-invariance of $\mathbb{P}$, $\mathbb{E}[g_n \circ T^m] = \mathbb{E}[g_n] = a_n$, so taking expectations in line 2 gives $a_{m+n} \le a_m + a_n$.
6. Fix any real $L > \gamma$; by definition of infimum, pick $m \ge 1$ such that $\frac{a_m}{m} < L$.
7. For any $n > m$, divide $n = q m + r$ with $q \ge 1$ and $0 \le r < m$.
8. Inducting $a_{k+j} \le a_k + a_j$ yields $a_n \le q a_m + a_r$ (setting $a_0 := 0$).
9. Set $C_m := \max_{0 \le r < m} |a_r| < \infty$; then $\frac{a_n}{n} \le \frac{q m}{n} \frac{a_m}{m} + \frac{C_m}{n}$.
10. As $n \to \infty$, $\frac{q m}{n} = 1 - \frac{r}{n} \to 1$ and $\frac{C_m}{n} \to 0$, so $\limsup_{n \to \infty} \frac{a_n}{n} \le \frac{a_m}{m} < L$.
11. Since $L > \gamma$ was arbitrary, $\limsup \frac{a_n}{n} \le \gamma \le \liminf \frac{a_n}{n}$, proving $\lim_{n \to \infty} \frac{a_n}{n} = \gamma$ (even if $\gamma = -\infty$).
12. Next reduce to a NONPOSITIVE subadditive sequence $h_n \le 0$ a.s.:
13. Define $S_n(\omega) := \sum_{k=0}^{n-1} g_1(T^k \omega) \in L^1(\mathbb{P})$ and $h_n(\omega) := g_n(\omega) - S_n(\omega)$ for $n \ge 1$ (and $h_0 := 0$).
14. Verify $h_n \le 0$ a.s. by induction on $n \ge 1$: at $n = 1$, $h_1 = g_1 - g_1 = 0 \le 0$.
15. If $g_n \le S_n$ a.s., then $g_{n+1}(\omega) \le g_n(\omega) + g_1(T^n \omega) \le S_n(\omega) + g_1(T^n \omega) = S_{n+1}(\omega)$ a.s., so $h_{n+1} \le 0$ a.s.
16. Verify subadditivity of $\{h_n\}$: since $S_{m+n}(\omega) = S_m(\omega) + S_n(T^m \omega)$,
17. $h_{m+n}(\omega) = g_{m+n}(\omega) - S_m(\omega) - S_n(T^m \omega) \le (g_m(\omega) - S_m(\omega)) + (g_n(T^m \omega) - S_n(T^m \omega)) = h_m(\omega) + h_n(T^m \omega)$ a.s.
18. Compute the expectation limit of $\{h_n\}$: $\mathbb{E}[S_n] = n \mathbb{E}[g_1]$, so $\frac{\mathbb{E}[h_n]}{n} = \frac{a_n}{n} - \mathbb{E}[g_1]$.
19. Setting $\gamma_h := \inf_{n \ge 1} \frac{\mathbb{E}[h_n]}{n} = \lim_{n \to \infty} \frac{\mathbb{E}[h_n]}{n} = \gamma - \mathbb{E}[g_1] \in [-\infty, 0]$ (since $h_n \le 0$).
20. By the Pointwise and $L^1$ Ergodic Theorem for ergodic $T$ and $g_1 \in L^1(\mathbb{P})$, $\lim_{n \to \infty} \frac{S_n(\omega)}{n} = \mathbb{E}[g_1]$ a.s. and in $L^1(\mathbb{P})$.
21. Because $\frac{g_n}{n} = \frac{h_n}{n} + \frac{S_n}{n}$, proving $\frac{h_n}{n} \to \gamma_h$ a.s. (and in $L^1$ when $\gamma_h > -\infty$) immediately proves $\frac{g_n}{n} \to \gamma$ a.s. (and in $L^1$ when $\gamma > -\infty$).
22. Fix a single $\mathbb{P}$-null set $N_0 \subset \Omega$ outside which $h_n(T^k \omega) \le 0$ and $h_{m+n}(T^k \omega) \le h_m(T^k \omega) + h_n(T^{k+m} \omega)$ hold for ALL $m, n \ge 1, k \ge 0$.
23. Note that $N_0$ exists as a countable union of null sets (since $T$ preserves $\mathbb{P}$-null sets).
Stage 2 (Invariance and constancy of $\underline{h} := \liminf h_n / n$ and $\overline{h} := \limsup h_n / n$).
24. Define measurable functions $\underline{h}, \overline{h} : \Omega \to [-\infty, 0]$ by $\underline{h}(\omega) := \liminf_{n \to \infty} \frac{h_n(\omega)}{n}$ and $\overline{h}(\omega) := \limsup_{n \to \infty} \frac{h_n(\omega)}{n}$.
25. For every $\omega \notin N_0$ and $n \ge 1$, subadditivity with $m = 1$ gives $h_{n+1}(\omega) \le h_1(\omega) + h_n(T\omega) = h_n(T\omega)$ (since $h_1 = 0$!).
26. Dividing by $n$ gives $\frac{n + 1}{n} \cdot \frac{h_{n+1}(\omega)}{n + 1} \le \frac{h_n(T\omega)}{n}$ for all $n \ge 1$ and $\omega \notin N_0$.
27. Taking $\liminf_{n \to \infty}$ and $\limsup_{n \to \infty}$ (using $\frac{n+1}{n} \to 1$ and $h_n \le 0$) yields:
28. $\underline{h}(\omega) \le \underline{h}(T\omega)$ and $\overline{h}(\omega) \le \overline{h}(T\omega)$ almost surely.
29. Prove that any measurable $f : \Omega \to [-\infty, 0]$ satisfying $f \le f \circ T$ a.s. obeys $f = f \circ T$ a.s.:
30. Let $\phi(x) := \arctan(x)$ (extending $\phi(-\infty) := -\pi / 2$), which is strictly increasing and bounded in $[-\pi / 2, 0]$.
31. Then $0 \le \phi(f \circ T) - \phi(f) \in L^1(\mathbb{P})$ a.s.
32. By $T$-invariance of $\mathbb{P}$, $\mathbb{E}[\phi(f \circ T) - \phi(f)] = \mathbb{E}[\phi(f) \circ T] - \mathbb{E}[\phi(f)] = 0$.
33. A nonnegative integrable function with expectation $0$ vanishes a.s., so $\phi(f \circ T) = \phi(f)$ a.s., hence $f \circ T = f$ a.s. by injectivity of $\phi$.
34. Applying lines 29-33 to $\underline{h}$ and $\overline{h}$ shows BOTH are $T$-invariant a.s.
35. Because $T$ is ergodic, every a.s. $T$-invariant measurable function into $[-\infty, 0]$ is a.s. constant:
36. Indeed, for every $c \in \mathbb{R}$, $\{f \le c\}$ is a.s. $T$-invariant, so $\mathbb{P}(f \le c) \in \{0, 1\}$; letting $c_* := \inf\{c \in \mathbb{R} : \mathbb{P}(f \le c) = 1\} \in [-\infty, 0]$ forces $f = c_*$ a.s.
37. Thus there exist constants $\alpha, \beta \in [-\infty, 0]$ with $\alpha \le \beta$ such that $\underline{h} = \alpha$ a.s. and $\overline{h} = \beta$ a.s.
Stage 3 (Averaged-shift upper bound proving $\overline{h} = \beta \le \gamma_h$ without $T^m$-ergodicity).
38. Fix an arbitrary integer $m \ge 1$, and consider any integer $n > 2 m$ and any $\omega \notin N_0$.
39. For each offset $j \in \{0, 1, \dots, m - 1\}$, divide $n - j = q_j m + r_j$ with $q_j := \lfloor (n - j)/m \rfloor \ge 1$ and $0 \le r_j < m$.
40. Partition the interval $[0, n)$ into $[0, j)$, the $q_j$ blocks $[j + i m,\; j + (i + 1) m)$ ($0 \le i < q_j$), and $[n - r_j, n)$.
41. Applying subadditivity of $\{h_k\}$ along this partition (line 22) yields:
42. $h_n(\omega) \le h_j(\omega) + \sum_{i=0}^{q_j - 1} h_m(T^{j + i m} \omega) + h_{r_j}(T^{n - r_j} \omega)$ (using $h_0 = 0$).
43. Because $h_j(\omega) \le 0$ and $h_{r_j}(T^{n - r_j} \omega) \le 0$ (line 22), BOTH boundary terms drop out:
44. $h_n(\omega) \le \sum_{i=0}^{q_j - 1} h_m(T^{j + i m} \omega)$ for every $j \in \{0, 1, \dots, m - 1\}$.
45. Sum line 44 over all $j \in \{0, 1, \dots, m - 1\}$:
46. $m h_n(\omega) \le \sum_{j=0}^{m-1} \sum_{i=0}^{q_j - 1} h_m(T^{j + i m} \omega)$.
47. Verify which indices $k = j + i m$ appear in the double sum of line 46:
48. Every $k \ge 0$ writes uniquely as $k = i m + j$ with $0 \le j < m, i \ge 0$.
49. The condition $i \le q_j - 1 = \lfloor (n - j)/m \rfloor - 1$ is equivalent to $(i + 1) m \le n - j \iff k + m \le n \iff 0 \le k \le n - m$.
50. Therefore the double sum in line 46 contains EVERY $k \in \{0, 1, \dots, n - m\}$ EXACTLY ONCE:
51. $m h_n(\omega) \le \sum_{k=0}^{n - m} h_m(T^k \omega)$ for every $n > 2 m$ and $\omega \notin N_0$!
52. Divide line 51 by $m n > 0$:
53. $\frac{h_n(\omega)}{n} \le \frac{1}{m} \cdot \frac{n - m + 1}{n} \cdot \frac{1}{n - m + 1} \sum_{k=0}^{n - m} h_m(T^k \omega)$.
54. Because $h_m \in L^1(\mathbb{P})$ and $T$ itself is ergodic (line 1), the Pointwise Ergodic Theorem gives:
55. $\lim_{n \to \infty} \frac{1}{n - m + 1} \sum_{k=0}^{n - m} h_m(T^k \omega) = \mathbb{E}[h_m]$ almost surely.
56. Since $\frac{n - m + 1}{n} \to 1$, taking $\limsup_{n \to \infty}$ in line 53 yields $\beta = \overline{h}(\omega) \le \frac{\mathbb{E}[h_m]}{m}$ a.s.
57. Since $m \ge 1$ was arbitrary, taking the infimum over all $m \ge 1$ proves $\beta \le \gamma_h$!
58. In particular, if $\gamma_h = -\infty$ (i.e. $\gamma = -\infty$), then $-\infty \le \alpha \le \beta \le \gamma_h = -\infty$ forces $\alpha = \beta = -\infty$, proving $\frac{h_n}{n} \to -\infty$ a.s. already!
Stage 4 (Greedy non-overlapping block cover proving $\gamma_h \le \alpha$ when $\gamma_h > -\infty$).
59. Assume henceforth that $\gamma_h > -\infty$, so $\gamma_h \in (-\infty, 0]$ and $\alpha \le \beta \le \gamma_h \le 0$.
60. Fix an arbitrary truncation level $M > 0$ and define the finite constant $\alpha_M := \max(\alpha, -M) \in [-M, 0]$.
61. Fix an arbitrary $\varepsilon > 0$; we prove $\gamma_h \le \alpha_M + 2 \varepsilon$.
62. If $\alpha_M + \varepsilon > 0$, then since $\gamma_h \le 0$ (line 59), we IMMEDIATELY have $\gamma_h \le 0 < \alpha_M + \varepsilon < \alpha_M + 2 \varepsilon$!
63. Assume therefore that $c := \alpha_M + \varepsilon \le 0$ (note $c \in [-M + \varepsilon, 0]$ and $\alpha \le \alpha_M < c \le 0$).
64. For each integer $N \ge 1$, define the measurable event:
65. $B_N := \left\{\omega \in \Omega : \exists\, k \in \{1, \dots, N\} \text{ such that } h_k(\omega) \le k c\right\}$.
66. Clearly $B_1 \subseteq B_2 \subseteq B_3 \subseteq \dots$ is an increasing sequence of measurable sets.
67. Verify $\mathbb{P}(\bigcup_{N=1}^\infty B_N) = 1$: for a.e. $\omega$, $\liminf_{k \to \infty} \frac{h_k(\omega)}{k} = \alpha < c$.
68. Hence for a.e. $\omega$, there exists $k \ge 1$ with $\frac{h_k(\omega)}{k} < c$, so $\omega \in B_k \subseteq \bigcup_{N=1}^\infty B_N$.
69. By continuity from below of $\mathbb{P}$, $\lim_{N \to \infty} \mathbb{P}(B_N^c) = 0$.
70. Choose and fix an integer $N \ge 1$ large enough that $M \cdot \mathbb{P}(B_N^c) < \varepsilon$.
71. Now fix any integer $n > N$ and any $\omega \notin N_0$, and define a greedy partition of $\{0, 1, \dots, n - 1\}$:
72. Set $i_0 := 0$. Inductively, given $i_r \in \{0, 1, \dots, n - 1\}$:
73. Case A ($i_r \le n - N$ and $T^{i_r} \omega \in B_N$): let $k_r := \min\{k \in \{1, \dots, N\} : h_k(T^{i_r} \omega) \le k c\}$ and set $i_{r+1} := i_r + k_r \le n$.
74. Case B ($i_r \le n - N$ and $T^{i_r} \omega \notin B_N$): set $k_r := 1$ and $i_{r+1} := i_r + 1 \le n$.
75. Case C ($i_r > n - N$): set $k_r := 1$ and $i_{r+1} := i_r + 1 \le n$.
76. Since $i_{r+1} \ge i_r + 1$, the recursion terminates at some finite step $R = R(\omega) \le n$ with $i_R = n$.
77. The intervals $[i_r, i_{r+1})$ ($0 \le r < R$) partition $\{0, 1, \dots, n - 1\}$ into disjoint consecutive blocks of lengths $k_r \ge 1$ with $\sum_{r=0}^{R-1} k_r = n$.
78. Let $\mathcal{G}(\omega) := \{0 \le r < R : \text{Case A occurred at } i_r\}$ be the set of good blocks.
79. Apply subadditivity along the partition $\{[i_r, i_{r+1})\}_{r=0}^{R-1}$ (line 22):
80. $h_n(\omega) \le \sum_{r=0}^{R-1} h_{k_r}(T^{i_r} \omega) = \sum_{r \in \mathcal{G}(\omega)} h_{k_r}(T^{i_r} \omega) + \sum_{r \notin \mathcal{G}(\omega)} h_1(T^{i_r} \omega)$.
81. In Case B and Case C ($r \notin \mathcal{G}(\omega)$), $k_r = 1$ and $h_1(T^{i_r} \omega) = 0$ (line 14).
82. In Case A ($r \in \mathcal{G}(\omega)$), line 73 gives $h_{k_r}(T^{i_r} \omega) \le k_r c$.
83. Substituting lines 81-82 into line 80 gives:
84. $h_n(\omega) \le c \sum_{r \in \mathcal{G}(\omega)} k_r = c \cdot L_{\mathrm{good}}(\omega)$, where $L_{\mathrm{good}}(\omega) := \sum_{r \in \mathcal{G}(\omega)} k_r$.
85. Lower-bound $L_{\mathrm{good}}(\omega)$ by counting the non-good steps $r \notin \mathcal{G}(\omega)$ (each of length $1$):
86. In Case B, $i_r \in \{0, \dots, n - N\}$ satisfies $T^{i_r} \omega \in B_N^c$; the total number of such $r$ is at most $\sum_{j=0}^{n-1} \mathbf{1}_{B_N^c}(T^j \omega)$.
87. In Case C, $i_r \in \{n - N + 1, \dots, n - 1\}$; there are at most $N - 1 < N$ such indices.
88. Since every $j \in \{0, \dots, n - 1\}$ belongs to either a good block, a Case B step, or a Case C step:
89. $L_{\mathrm{good}}(\omega) = n - |\{r : \text{Case B}\}| - |\{r : \text{Case C}\}| \ge n - N - \sum_{j=0}^{n-1} \mathbf{1}_{B_N^c}(T^j \omega)$.
90. Because $c = \alpha_M + \varepsilon \le 0$ (line 63!), multiplying line 89 by $c \le 0$ reverses the inequality:
91. $h_n(\omega) \le c \cdot L_{\mathrm{good}}(\omega) \le c\left(n - N - \sum_{j=0}^{n-1} \mathbf{1}_{B_N^c}(T^j \omega)\right)$ for a.e. $\omega \in \Omega$!
92. Take expectations on both sides of line 91 (using $\mathbb{P}(T^{-j}(B_N^c)) = \mathbb{P}(B_N^c)$ by $T$-invariance):
93. $\mathbb{E}[h_n] \le c\big(n - N - n \mathbb{P}(B_N^c)\big) = n c (1 - \mathbb{P}(B_N^c)) - N c$.
94. Divide line 93 by $n > 0$: $\frac{\mathbb{E}[h_n]}{n} \le c (1 - \mathbb{P}(B_N^c)) - \frac{N c}{n}$.
95. Send $n \to \infty$ using $\lim_{n \to \infty} \frac{\mathbb{E}[h_n]}{n} = \gamma_h$ (line 19) and $\frac{N c}{n} \to 0$:
96. $\gamma_h \le c (1 - \mathbb{P}(B_N^c)) = c - c \mathbb{P}(B_N^c)$.
97. Since $c = \alpha_M + \varepsilon \in [-M, 0]$ (as $\alpha_M \ge -M$ and $\varepsilon > 0$), we have $-c \le M$.
98. Substituting $-c \le M$ and line 70 ($M \mathbb{P}(B_N^c) < \varepsilon$) into line 96 yields:
99. $\gamma_h \le \alpha_M + \varepsilon + M \mathbb{P}(B_N^c) < \alpha_M + 2 \varepsilon$!
100. Combining lines 62 and 99 proves $\gamma_h \le \alpha_M + 2 \varepsilon$ for EVERY $\varepsilon > 0$.
101. Letting $\varepsilon \downarrow 0$ yields $\gamma_h \le \alpha_M = \max(\alpha, -M)$ for EVERY $M > 0$.
102. Letting $M \to +\infty$ proves $\gamma_h \le \alpha$ (in particular $\alpha > -\infty$ whenever $\gamma_h > -\infty$!).
103. Combining line 102 ($\gamma_h \le \alpha$) with line 37 ($\alpha \le \beta$) and line 57 ($\beta \le \gamma_h$) forces $\alpha = \beta = \gamma_h$!
104. Hence $\lim_{n \to \infty} \frac{h_n(\omega)}{n} = \gamma_h$ almost surely.
Stage 5 ($L^1$-convergence when $\gamma > -\infty$, recovery of $g_n / n$, and verification checks).
105. Assume $\gamma > -\infty$ (equivalently $\gamma_h \in (-\infty, 0]$), and prove $\lim_{n \to \infty} \mathbb{E}\!\left[\left|\frac{h_n}{n} - \gamma_h\right|\right] = 0$.
106. Define the nonnegative integrable random variables $X_n := -\frac{h_n}{n} \ge 0$ a.s. and constant $X := -\gamma_h \ge 0$.
107. By line 104, $X_n \to X$ a.s., and by line 19, $\lim_{n \to \infty} \mathbb{E}[X_n] = \lim_{n \to \infty} \left(-\frac{\mathbb{E}[h_n]}{n}\right) = -\gamma_h = \mathbb{E}[X] < \infty$.
108. Observe the pointwise identity $|X_n - X| = (X_n - X) + 2 (X - X_n)_+$, where $(u)_+ := \max(u, 0)$.
109. Notice that $0 \le (X - X_n)_+ \le X$ a.s. (since $X_n \ge 0$ and $X \ge 0$ are nonnegative!), and $(X - X_n)_+ \to 0$ a.s.
110. Because the constant $X = -\gamma_h \in L^1(\mathbb{P})$ dominates $(X - X_n)_+$, the Dominated Convergence Theorem gives $\lim_{n \to \infty} \mathbb{E}[(X - X_n)_+] = 0$.
111. Taking expectations in line 108 yields $\mathbb{E}[|X_n - X|] = (\mathbb{E}[X_n] - \mathbb{E}[X]) + 2 \mathbb{E}[(X - X_n)_+] \to 0 + 0 = 0$!
112. Thus $\frac{h_n}{n} \to \gamma_h$ in $L^1(\mathbb{P})$ whenever $\gamma > -\infty$.
113. Recover the original sequence $g_n = h_n + S_n$ (line 13):
114. Almost surely, $\lim_{n \to \infty} \frac{g_n(\omega)}{n} = \lim_{n \to \infty} \frac{h_n(\omega)}{n} + \lim_{n \to \infty} \frac{S_n(\omega)}{n} = (\gamma - \mathbb{E}[g_1]) + \mathbb{E}[g_1] = \gamma$ (lines 20, 58, 104).
115. When $\gamma > -\infty$, by the triangle inequality in $L^1(\mathbb{P})$:
116. $\left\|\frac{g_n}{n} - \gamma\right\|_{L^1} \le \left\|\frac{h_n}{n} - \gamma_h\right\|_{L^1} + \left\|\frac{S_n}{n} - \mathbb{E}[g_1]\right\|_{L^1} \to 0$ (lines 20, 112).
117. Verify auxiliary details and boundary cases cleanly:
118. Check line 11 at $\gamma = -\infty$: for EVERY $L \in \mathbb{R}$, some $m \ge 1$ has $a_m / m < L$, so lines 7-10 give $\limsup a_n / n < L$; sending $L \to -\infty$ gives $\lim a_n / n = -\infty$.
119. Check line 114 arithmetic at $\gamma = -\infty$: $\gamma_h = -\infty$ while $\mathbb{E}[g_1] \in \mathbb{R}$ is finite, so $-\infty + \mathbb{E}[g_1] = -\infty = \gamma$ with no $\infty - \infty$ indeterminacy.
120. Check line 22 null set $N_0$: for each $(m, n, k) \in \mathbb{N} \times \mathbb{N} \times \mathbb{Z}_{\ge 0}$, $N_{m,n,k} := T^{-k}(\{g_{m+n} > g_m + g_n \circ T^m\})$ has $\mathbb{P}(N_{m,n,k}) = 0$; countable union $N_0$ has $\mathbb{P}(N_0) = 0$.
121. Check line 26 sign: $h_{n+1}(\omega) \le h_n(T\omega) \le 0$ and $\frac{n+1}{n} > 0$, so dividing by $n > 0$ preserves $\le$.
122. Check line 27 limits: $\lim_{n \to \infty} \frac{n+1}{n} = 1 > 0$ preserves $\liminf$ and $\limsup$ even when values equal $-\infty$.
123. Check line 36 ergodicity constancy: if $c_* = -\infty$, then $\mathbb{P}(f \le -k) = 1$ for all $k \ge 1$, so $\mathbb{P}(f = -\infty) = 1$.
124. If $c_* \in (-\infty, 0]$, then $\mathbb{P}(f \le c_* + 1/k) = 1$ and $\mathbb{P}(f \le c_* - 1/k) = 0$ for all $k \ge 1$, forcing $\mathbb{P}(f = c_*) = 1$.
125. Check line 42 at $j = 0$ or $r_j = 0$: we set $h_0 := 0$, and $h_n \le \sum_{i=0}^{q_0 - 1} h_m(T^{im} \omega) + h_{r_0}(T^{n - r_0} \omega)$ holds cleanly.
126. Check line 49 index bijection: if $0 \le k \le n - m$, write $k = i m + j$ ($0 \le j < m$); then $i m + m = k + m - j \le n - j$, so $i \le \lfloor (n-j)/m \rfloor - 1 = q_j - 1$.
127. Conversely, $i \le q_j - 1$ implies $(i + 1) m \le n - j$, so $k = i m + j \le n - m$, confirming the exact bijection.
128. Check line 73 measurability: $L_{\mathrm{good}}(\omega)$ is not even needed to be integrated directly—line 91 bounds $h_n(\omega)$ a.s. by an explicit measurable function of $\omega$!
129. Check line 73 overshoot: since $i_r \le n - N$ and $k_r \le N$, $i_{r+1} = i_r + k_r \le n$, so the greedy cover never exceeds $n$.
130. Check line 86 distinctness of Case B indices: the indices $i_0 < i_1 < \dots < i_{R-1}$ are strictly increasing inside $\{0, \dots, n - 1\}$, so each $j$ with $T^j \omega \in B_N^c$ is counted at most once.
131. Check line 87 count of Case C indices: $i_r > n - N$ and $i_r \le n - 1$ allows at most $N - 1 < N$ distinct integers $i_r$.
132. Check line 89 when $n - N - \sum_{j=0}^{n-1} \mathbf{1}_{B_N^c}(T^j \omega) < 0$: since $L_{\mathrm{good}}(\omega) \ge 0$, the inequality $L_{\mathrm{good}}(\omega) \ge n - N - \sum \mathbf{1}_{B_N^c}(T^j \omega)$ STILL holds automatically!
133. Check line 97 bound $-c \le M$: since $\alpha_M = \max(\alpha, -M) \ge -M$ and $\varepsilon > 0$, $c = \alpha_M + \varepsilon > -M$, so $-c < M$.
134. Check line 108 identity: if $X_n \ge X$, RHS $= (X_n - X) + 0 = |X_n - X|$; if $X_n < X$, RHS $= (X_n - X) + 2(X - X_n) = X - X_n = |X_n - X|$.
135. Check the additive special case $g_n = \sum_{k=0}^{n-1} g_1 \circ T^k$: here $h_n \equiv 0$, $\gamma = \mathbb{E}[g_1]$, recovering the classical pointwise ergodic theorem.
136. Check the degenerate deterministic case $g_n = -n^2$: subadditive since $-(m+n)^2 \le -m^2 - n^2$, $\gamma = -\infty$, and $g_n / n = -n \to -\infty$ a.s.
137. Check $g_n$ bounded below by $-K n$: then $\gamma \ge -K > -\infty$, so both a.s. and $L^1$ convergence hold.
138. Check measurability of $B_N$: $B_N = \bigcup_{k=1}^N \{h_k \le k c\}$ is a finite union of $\mathcal{F}$-measurable sets.
139. Check line 17 integrability: $g_n \in L^1$ and $S_n \in L^1$ imply $h_n \in L^1(\mathbb{P})$ for all $n \ge 1$.
140. Check line 55 ergodicity of $T$: note $T^m$ was NEVER assumed ergodic—only ergodicity of $T$ itself was used in line 55!
141. Check line 90 sign: $c \le 0$ was explicitly enforced in line 63 (after line 62 disposed of $c > 0$).
142. Check line 102 limit: $\gamma_h \le \max(\alpha, -M)$ for all $M > 0$; if $\alpha = -\infty$ then $\gamma_h \le -M$ for all $M$, contradicting $\gamma_h > -\infty$, so $\alpha > -\infty$ and picking $M > -\alpha$ gives $\gamma_h \le \alpha$.
143. Check that both $\gamma = -\infty$ (line 58) and $\gamma > -\infty$ (lines 104, 114, 116) are completely covered.
144. Thus $\lim_{n \to \infty} \frac{g_n}{n} = \gamma$ a.s., and in $L^1(\mathbb{P})$ whenever $\gamma > -\infty$.
145. This completes the proof.
