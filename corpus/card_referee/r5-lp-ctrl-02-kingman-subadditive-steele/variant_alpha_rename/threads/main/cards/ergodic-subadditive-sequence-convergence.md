+++
title = "Almost sure and L^1 convergence of integrable subadditive cocycles over ergodic systems"
kind = "claim"
+++

## Statement

Let $(Y, \mathcal{B}, \mu, \tau)$ be an ergodic measure-preserving probability dynamical system, and let $\{f_n\}_{n=1}^\infty \subset L^1(\mu)$ be a subadditive sequence: $f_{m+n}(x) \le f_m(x) + f_n(\tau^m x)$ almost surely for all $m, n \ge 1$. Set $\gamma := \inf_{n \ge 1} \frac{1}{n} \mathbf{E}[f_n] \in [-\infty, \infty)$. Then $\lim_{n \to \infty} \frac{f_n(x)}{n} = \gamma$ almost surely, and if $\gamma > -\infty$, then $\frac{f_n}{n} \to \gamma$ in $L^1(\mu)$ as well.

## Proof

Stage 1 (Subadditive expectations, convergence of $\mathbf{E}[f_n]/n$, and reduction to $u_n \le 0$).
1. Let $(Y, \mathcal{B}, \mu, \tau)$ be an ergodic measure-preserving probability dynamical system.
2. Let $\{f_n\}_{n=1}^\infty \subset L^1(\mu)$ satisfy subadditivity: $f_{m+n}(x) \le f_m(x) + f_n(\tau^m x)$ a.s. for all $m, n \ge 1$.
3. Set $a_n := \mathbf{E}[f_n] \in \mathbb{R}$ and $\gamma := \inf_{n \ge 1} \frac{a_n}{n} \in [-\infty, \infty)$.
4. First prove $\lim_{n \to \infty} \frac{a_n}{n} = \gamma$:
5. By $\tau$-invariance of $\mu$, $\mathbf{E}[f_n \circ \tau^m] = \mathbf{E}[f_n] = a_n$, so taking expectations in line 2 gives $a_{m+n} \le a_m + a_n$.
6. Fix any real $L > \gamma$; by definition of infimum, pick $m \ge 1$ such that $\frac{a_m}{m} < L$.
7. For any $n > m$, divide $n = q m + r$ with $q \ge 1$ and $0 \le r < m$.
8. Inducting $a_{k+j} \le a_k + a_j$ yields $a_n \le q a_m + a_r$ (setting $a_0 := 0$).
9. Set $C_m := \max_{0 \le r < m} |a_r| < \infty$; then $\frac{a_n}{n} \le \frac{q m}{n} \frac{a_m}{m} + \frac{C_m}{n}$.
10. As $n \to \infty$, $\frac{q m}{n} = 1 - \frac{r}{n} \to 1$ and $\frac{C_m}{n} \to 0$, so $\limsup_{n \to \infty} \frac{a_n}{n} \le \frac{a_m}{m} < L$.
11. Since $L > \gamma$ was arbitrary, $\limsup \frac{a_n}{n} \le \gamma \le \liminf \frac{a_n}{n}$, proving $\lim_{n \to \infty} \frac{a_n}{n} = \gamma$ (even if $\gamma = -\infty$).
12. Next reduce to a NONPOSITIVE subadditive sequence $u_n \le 0$ a.s.:
13. Define $S_n(x) := \sum_{k=0}^{n-1} f_1(\tau^k x) \in L^1(\mu)$ and $u_n(x) := f_n(x) - S_n(x)$ for $n \ge 1$ (and $u_0 := 0$).
14. Verify $u_n \le 0$ a.s. by induction on $n \ge 1$: at $n = 1$, $u_1 = f_1 - f_1 = 0 \le 0$.
15. If $f_n \le S_n$ a.s., then $f_{n+1}(x) \le f_n(x) + f_1(\tau^n x) \le S_n(x) + f_1(\tau^n x) = S_{n+1}(x)$ a.s., so $u_{n+1} \le 0$ a.s.
16. Verify subadditivity of $\{u_n\}$: since $S_{m+n}(x) = S_m(x) + S_n(\tau^m x)$,
17. $u_{m+n}(x) = f_{m+n}(x) - S_m(x) - S_n(\tau^m x) \le (f_m(x) - S_m(x)) + (f_n(\tau^m x) - S_n(\tau^m x)) = u_m(x) + u_n(\tau^m x)$ a.s.
18. Compute the expectation limit of $\{u_n\}$: $\mathbf{E}[S_n] = n \mathbf{E}[f_1]$, so $\frac{\mathbf{E}[u_n]}{n} = \frac{a_n}{n} - \mathbf{E}[f_1]$.
19. Setting $\gamma_u := \inf_{n \ge 1} \frac{\mathbf{E}[u_n]}{n} = \lim_{n \to \infty} \frac{\mathbf{E}[u_n]}{n} = \gamma - \mathbf{E}[f_1] \in [-\infty, 0]$ (since $u_n \le 0$).
20. By the Pointwise and $L^1$ Ergodic Theorem for ergodic $\tau$ and $f_1 \in L^1(\mu)$, $\lim_{n \to \infty} \frac{S_n(x)}{n} = \mathbf{E}[f_1]$ a.s. and in $L^1(\mu)$.
21. Because $\frac{f_n}{n} = \frac{u_n}{n} + \frac{S_n}{n}$, proving $\frac{u_n}{n} \to \gamma_u$ a.s. (and in $L^1$ when $\gamma_u > -\infty$) immediately proves $\frac{f_n}{n} \to \gamma$ a.s. (and in $L^1$ when $\gamma > -\infty$).
22. Fix a single $\mu$-null set $N_0 \subset Y$ outside which $u_n(\tau^k x) \le 0$ and $u_{m+n}(\tau^k x) \le u_m(\tau^k x) + u_n(\tau^{k+m} x)$ hold for ALL $m, n \ge 1, k \ge 0$.
23. Note that $N_0$ exists as a countable union of null sets (since $\tau$ preserves $\mu$-null sets).
Stage 2 (Invariance and constancy of $\underline{u} := \liminf u_n / n$ and $\overline{u} := \limsup u_n / n$).
24. Define measurable functions $\underline{u}, \overline{u} : Y \to [-\infty, 0]$ by $\underline{u}(x) := \liminf_{n \to \infty} \frac{u_n(x)}{n}$ and $\overline{u}(x) := \limsup_{n \to \infty} \frac{u_n(x)}{n}$.
25. For every $x \notin N_0$ and $n \ge 1$, subadditivity with $m = 1$ gives $u_{n+1}(x) \le u_1(x) + u_n(\tau x) = u_n(\tau x)$ (since $u_1 = 0$!).
26. Dividing by $n$ gives $\frac{n + 1}{n} \cdot \frac{u_{n+1}(x)}{n + 1} \le \frac{u_n(\tau x)}{n}$ for all $n \ge 1$ and $x \notin N_0$.
27. Taking $\liminf_{n \to \infty}$ and $\limsup_{n \to \infty}$ (using $\frac{n+1}{n} \to 1$ and $u_n \le 0$) yields:
28. $\underline{u}(x) \le \underline{u}(\tau x)$ and $\overline{u}(x) \le \overline{u}(\tau x)$ almost surely.
29. Prove that any measurable $\varphi : Y \to [-\infty, 0]$ satisfying $\varphi \le \varphi \circ \tau$ a.s. obeys $\varphi = \varphi \circ \tau$ a.s.:
30. Let $\phi(t) := \arctan(t)$ (extending $\phi(-\infty) := -\pi / 2$), which is strictly increasing and bounded in $[-\pi / 2, 0]$.
31. Then $0 \le \phi(\varphi \circ \tau) - \phi(\varphi) \in L^1(\mu)$ a.s.
32. By $\tau$-invariance of $\mu$, $\mathbf{E}[\phi(\varphi \circ \tau) - \phi(\varphi)] = \mathbf{E}[\phi(\varphi) \circ \tau] - \mathbf{E}[\phi(\varphi)] = 0$.
33. A nonnegative integrable function with expectation $0$ vanishes a.s., so $\phi(\varphi \circ \tau) = \phi(\varphi)$ a.s., hence $\varphi \circ \tau = \varphi$ a.s. by injectivity of $\phi$.
34. Applying lines 29-33 to $\underline{u}$ and $\overline{u}$ shows BOTH are $\tau$-invariant a.s.
35. Because $\tau$ is ergodic, every a.s. $\tau$-invariant measurable function into $[-\infty, 0]$ is a.s. constant:
36. Indeed, for every $c \in \mathbb{R}$, $\{\varphi \le c\}$ is a.s. $\tau$-invariant, so $\mu(\varphi \le c) \in \{0, 1\}$; letting $c_* := \inf\{c \in \mathbb{R} : \mu(\varphi \le c) = 1\} \in [-\infty, 0]$ forces $\varphi = c_*$ a.s.
37. Thus there exist constants $\alpha, \beta \in [-\infty, 0]$ with $\alpha \le \beta$ such that $\underline{u} = \alpha$ a.s. and $\overline{u} = \beta$ a.s.
Stage 3 (Averaged-shift upper bound proving $\overline{u} = \beta \le \gamma_u$ without $\tau^m$-ergodicity).
38. Fix an arbitrary integer $m \ge 1$, and consider any integer $n > 2 m$ and any $x \notin N_0$.
39. For each offset $j \in \{0, 1, \dots, m - 1\}$, divide $n - j = q_j m + r_j$ with $q_j := \lfloor (n - j)/m \rfloor \ge 1$ and $0 \le r_j < m$.
40. Partition the interval $[0, n)$ into $[0, j)$, the $q_j$ blocks $[j + i m,\; j + (i + 1) m)$ ($0 \le i < q_j$), and $[n - r_j, n)$.
41. Applying subadditivity of $\{u_k\}$ along this partition (line 22) yields:
42. $u_n(x) \le u_j(x) + \sum_{i=0}^{q_j - 1} u_m(\tau^{j + i m} x) + u_{r_j}(\tau^{n - r_j} x)$ (using $u_0 = 0$).
43. Because $u_j(x) \le 0$ and $u_{r_j}(\tau^{n - r_j} x) \le 0$ (line 22), BOTH boundary terms drop out:
44. $u_n(x) \le \sum_{i=0}^{q_j - 1} u_m(\tau^{j + i m} x)$ for every $j \in \{0, 1, \dots, m - 1\}$.
45. Sum line 44 over all $j \in \{0, 1, \dots, m - 1\}$:
46. $m u_n(x) \le \sum_{j=0}^{m-1} \sum_{i=0}^{q_j - 1} u_m(\tau^{j + i m} x)$.
47. Verify which indices $k = j + i m$ appear in the double sum of line 46:
48. Every $k \ge 0$ writes uniquely as $k = i m + j$ with $0 \le j < m, i \ge 0$.
49. The condition $i \le q_j - 1 = \lfloor (n - j)/m \rfloor - 1$ is equivalent to $(i + 1) m \le n - j \iff k + m \le n \iff 0 \le k \le n - m$.
50. Therefore the double sum in line 46 contains EVERY $k \in \{0, 1, \dots, n - m\}$ EXACTLY ONCE:
51. $m u_n(x) \le \sum_{k=0}^{n - m} u_m(\tau^k x)$ for every $n > 2 m$ and $x \notin N_0$!
52. Divide line 51 by $m n > 0$:
53. $\frac{u_n(x)}{n} \le \frac{1}{m} \cdot \frac{n - m + 1}{n} \cdot \frac{1}{n - m + 1} \sum_{k=0}^{n - m} u_m(\tau^k x)$.
54. Because $u_m \in L^1(\mu)$ and $\tau$ itself is ergodic (line 1), the Pointwise Ergodic Theorem gives:
55. $\lim_{n \to \infty} \frac{1}{n - m + 1} \sum_{k=0}^{n - m} u_m(\tau^k x) = \mathbf{E}[u_m]$ almost surely.
56. Since $\frac{n - m + 1}{n} \to 1$, taking $\limsup_{n \to \infty}$ in line 53 yields $\beta = \overline{u}(x) \le \frac{\mathbf{E}[u_m]}{m}$ a.s.
57. Since $m \ge 1$ was arbitrary, taking the infimum over all $m \ge 1$ proves $\beta \le \gamma_u$!
58. In particular, if $\gamma_u = -\infty$ (i.e. $\gamma = -\infty$), then $-\infty \le \alpha \le \beta \le \gamma_u = -\infty$ forces $\alpha = \beta = -\infty$, proving $\frac{u_n}{n} \to -\infty$ a.s. already!
Stage 4 (Greedy non-overlapping block cover proving $\gamma_u \le \alpha$ when $\gamma_u > -\infty$).
59. Assume henceforth that $\gamma_u > -\infty$, so $\gamma_u \in (-\infty, 0]$ and $\alpha \le \beta \le \gamma_u \le 0$.
60. Fix an arbitrary truncation level $M > 0$ and define the finite constant $\alpha_M := \max(\alpha, -M) \in [-M, 0]$.
61. Fix an arbitrary $\varepsilon > 0$; we prove $\gamma_u \le \alpha_M + 2 \varepsilon$.
62. If $\alpha_M + \varepsilon > 0$, then since $\gamma_u \le 0$ (line 59), we IMMEDIATELY have $\gamma_u \le 0 < \alpha_M + \varepsilon < \alpha_M + 2 \varepsilon$!
63. Assume therefore that $c := \alpha_M + \varepsilon \le 0$ (note $c \in [-M + \varepsilon, 0]$ and $\alpha \le \alpha_M < c \le 0$).
64. For each integer $N \ge 1$, define the measurable event:
65. $B_N := \left\{x \in Y : \exists\, k \in \{1, \dots, N\} \text{ such that } u_k(x) \le k c\right\}$.
66. Clearly $B_1 \subseteq B_2 \subseteq B_3 \subseteq \dots$ is an increasing sequence of measurable sets.
67. Verify $\mu(\bigcup_{N=1}^\infty B_N) = 1$: for a.e. $x$, $\liminf_{k \to \infty} \frac{u_k(x)}{k} = \alpha < c$.
68. Hence for a.e. $x$, there exists $k \ge 1$ with $\frac{u_k(x)}{k} < c$, so $x \in B_k \subseteq \bigcup_{N=1}^\infty B_N$.
69. By continuity from below of $\mu$, $\lim_{N \to \infty} \mu(B_N^c) = 0$.
70. Choose and fix an integer $N \ge 1$ large enough that $M \cdot \mu(B_N^c) < \varepsilon$.
71. Now fix any integer $n > N$ and any $x \notin N_0$, and define a greedy partition of $\{0, 1, \dots, n - 1\}$:
72. Set $i_0 := 0$. Inductively, given $i_r \in \{0, 1, \dots, n - 1\}$:
73. Case A ($i_r \le n - N$ and $\tau^{i_r} x \in B_N$): let $k_r := \min\{k \in \{1, \dots, N\} : u_k(\tau^{i_r} x) \le k c\}$ and set $i_{r+1} := i_r + k_r \le n$.
74. Case B ($i_r \le n - N$ and $\tau^{i_r} x \notin B_N$): set $k_r := 1$ and $i_{r+1} := i_r + 1 \le n$.
75. Case C ($i_r > n - N$): set $k_r := 1$ and $i_{r+1} := i_r + 1 \le n$.
76. Since $i_{r+1} \ge i_r + 1$, the recursion terminates at some finite step $R = R(x) \le n$ with $i_R = n$.
77. The intervals $[i_r, i_{r+1})$ ($0 \le r < R$) partition $\{0, 1, \dots, n - 1\}$ into disjoint consecutive blocks of lengths $k_r \ge 1$ with $\sum_{r=0}^{R-1} k_r = n$.
78. Let $\mathcal{G}(x) := \{0 \le r < R : \text{Case A occurred at } i_r\}$ be the set of good blocks.
79. Apply subadditivity along the partition $\{[i_r, i_{r+1})\}_{r=0}^{R-1}$ (line 22):
80. $u_n(x) \le \sum_{r=0}^{R-1} u_{k_r}(\tau^{i_r} x) = \sum_{r \in \mathcal{G}(x)} u_{k_r}(\tau^{i_r} x) + \sum_{r \notin \mathcal{G}(x)} u_1(\tau^{i_r} x)$.
81. In Case B and Case C ($r \notin \mathcal{G}(x)$), $k_r = 1$ and $u_1(\tau^{i_r} x) = 0$ (line 14).
82. In Case A ($r \in \mathcal{G}(x)$), line 73 gives $u_{k_r}(\tau^{i_r} x) \le k_r c$.
83. Substituting lines 81-82 into line 80 gives:
84. $u_n(x) \le c \sum_{r \in \mathcal{G}(x)} k_r = c \cdot L_{\mathrm{good}}(x)$, where $L_{\mathrm{good}}(x) := \sum_{r \in \mathcal{G}(x)} k_r$.
85. Lower-bound $L_{\mathrm{good}}(x)$ by counting the non-good steps $r \notin \mathcal{G}(x)$ (each of length $1$):
86. In Case B, $i_r \in \{0, \dots, n - N\}$ satisfies $\tau^{i_r} x \in B_N^c$; the total number of such $r$ is at most $\sum_{j=0}^{n-1} \mathbf{1}_{B_N^c}(\tau^j x)$.
87. In Case C, $i_r \in \{n - N + 1, \dots, n - 1\}$; there are at most $N - 1 < N$ such indices.
88. Since every $j \in \{0, \dots, n - 1\}$ belongs to either a good block, a Case B step, or a Case C step:
89. $L_{\mathrm{good}}(x) = n - |\{r : \text{Case B}\}| - |\{r : \text{Case C}\}| \ge n - N - \sum_{j=0}^{n-1} \mathbf{1}_{B_N^c}(\tau^j x)$.
90. Because $c = \alpha_M + \varepsilon \le 0$ (line 63!), multiplying line 89 by $c \le 0$ reverses the inequality:
91. $u_n(x) \le c \cdot L_{\mathrm{good}}(x) \le c\left(n - N - \sum_{j=0}^{n-1} \mathbf{1}_{B_N^c}(\tau^j x)\right)$ for a.e. $x \in Y$!
92. Take expectations on both sides of line 91 (using $\mu(\tau^{-j}(B_N^c)) = \mu(B_N^c)$ by $\tau$-invariance):
93. $\mathbf{E}[u_n] \le c\big(n - N - n \mu(B_N^c)\big) = n c (1 - \mu(B_N^c)) - N c$.
94. Divide line 93 by $n > 0$: $\frac{\mathbf{E}[u_n]}{n} \le c (1 - \mu(B_N^c)) - \frac{N c}{n}$.
95. Send $n \to \infty$ using $\lim_{n \to \infty} \frac{\mathbf{E}[u_n]}{n} = \gamma_u$ (line 19) and $\frac{N c}{n} \to 0$:
96. $\gamma_u \le c (1 - \mu(B_N^c)) = c - c \mu(B_N^c)$.
97. Since $c = \alpha_M + \varepsilon \in [-M, 0]$ (as $\alpha_M \ge -M$ and $\varepsilon > 0$), we have $-c \le M$.
98. Substituting $-c \le M$ and line 70 ($M \mu(B_N^c) < \varepsilon$) into line 96 yields:
99. $\gamma_u \le \alpha_M + \varepsilon + M \mu(B_N^c) < \alpha_M + 2 \varepsilon$!
100. Combining lines 62 and 99 proves $\gamma_u \le \alpha_M + 2 \varepsilon$ for EVERY $\varepsilon > 0$.
101. Letting $\varepsilon \downarrow 0$ yields $\gamma_u \le \alpha_M = \max(\alpha, -M)$ for EVERY $M > 0$.
102. Letting $M \to +\infty$ proves $\gamma_u \le \alpha$ (in particular $\alpha > -\infty$ whenever $\gamma_u > -\infty$!).
103. Combining line 102 ($\gamma_u \le \alpha$) with line 37 ($\alpha \le \beta$) and line 57 ($\beta \le \gamma_u$) forces $\alpha = \beta = \gamma_u$!
104. Hence $\lim_{n \to \infty} \frac{u_n(x)}{n} = \gamma_u$ almost surely.
Stage 5 ($L^1$-convergence when $\gamma > -\infty$, recovery of $f_n / n$, and verification checks).
105. Assume $\gamma > -\infty$ (equivalently $\gamma_u \in (-\infty, 0]$), and prove $\lim_{n \to \infty} \mathbf{E}\!\left[\left|\frac{u_n}{n} - \gamma_u\right|\right] = 0$.
106. Define the nonnegative integrable random variables $X_n := -\frac{u_n}{n} \ge 0$ a.s. and constant $X := -\gamma_u \ge 0$.
107. By line 104, $X_n \to X$ a.s., and by line 19, $\lim_{n \to \infty} \mathbf{E}[X_n] = \lim_{n \to \infty} \left(-\frac{\mathbf{E}[u_n]}{n}\right) = -\gamma_u = \mathbf{E}[X] < \infty$.
108. Observe the pointwise identity $|X_n - X| = (X_n - X) + 2 (X - X_n)_+$, where $(s)_+ := \max(s, 0)$.
109. Notice that $0 \le (X - X_n)_+ \le X$ a.s. (since $X_n \ge 0$ and $X \ge 0$ are nonnegative!), and $(X - X_n)_+ \to 0$ a.s.
110. Because the constant $X = -\gamma_u \in L^1(\mu)$ dominates $(X - X_n)_+$, the Dominated Convergence Theorem gives $\lim_{n \to \infty} \mathbf{E}[(X - X_n)_+] = 0$.
111. Taking expectations in line 108 yields $\mathbf{E}[|X_n - X|] = (\mathbf{E}[X_n] - \mathbf{E}[X]) + 2 \mathbf{E}[(X - X_n)_+] \to 0 + 0 = 0$!
112. Thus $\frac{u_n}{n} \to \gamma_u$ in $L^1(\mu)$ whenever $\gamma > -\infty$.
113. Recover the original sequence $f_n = u_n + S_n$ (line 13):
114. Almost surely, $\lim_{n \to \infty} \frac{f_n(x)}{n} = \lim_{n \to \infty} \frac{u_n(x)}{n} + \lim_{n \to \infty} \frac{S_n(x)}{n} = (\gamma - \mathbf{E}[f_1]) + \mathbf{E}[f_1] = \gamma$ (lines 20, 58, 104).
115. When $\gamma > -\infty$, by the triangle inequality in $L^1(\mu)$:
116. $\left\|\frac{f_n}{n} - \gamma\right\|_{L^1} \le \left\|\frac{u_n}{n} - \gamma_u\right\|_{L^1} + \left\|\frac{S_n}{n} - \mathbf{E}[f_1]\right\|_{L^1} \to 0$ (lines 20, 112).
117. Verify auxiliary details and boundary cases cleanly:
118. Check line 11 at $\gamma = -\infty$: for EVERY $L \in \mathbb{R}$, some $m \ge 1$ has $a_m / m < L$, so lines 7-10 give $\limsup a_n / n < L$; sending $L \to -\infty$ gives $\lim a_n / n = -\infty$.
119. Check line 114 arithmetic at $\gamma = -\infty$: $\gamma_u = -\infty$ while $\mathbf{E}[f_1] \in \mathbb{R}$ is finite, so $-\infty + \mathbf{E}[f_1] = -\infty = \gamma$ with no $\infty - \infty$ indeterminacy.
120. Check line 22 null set $N_0$: for each $(m, n, k) \in \mathbb{N} \times \mathbb{N} \times \mathbb{Z}_{\ge 0}$, $N_{m,n,k} := \tau^{-k}(\{f_{m+n} > f_m + f_n \circ \tau^m\})$ has $\mu(N_{m,n,k}) = 0$; countable union $N_0$ has $\mu(N_0) = 0$.
121. Check line 26 sign: $u_{n+1}(x) \le u_n(\tau x) \le 0$ and $\frac{n+1}{n} > 0$, so dividing by $n > 0$ preserves $\le$.
122. Check line 27 limits: $\lim_{n \to \infty} \frac{n+1}{n} = 1 > 0$ preserves $\liminf$ and $\limsup$ even when values equal $-\infty$.
123. Check line 36 ergodicity constancy: if $c_* = -\infty$, then $\mu(\varphi \le -k) = 1$ for all $k \ge 1$, so $\mu(\varphi = -\infty) = 1$.
124. If $c_* \in (-\infty, 0]$, then $\mu(\varphi \le c_* + 1/k) = 1$ and $\mu(\varphi \le c_* - 1/k) = 0$ for all $k \ge 1$, forcing $\mu(\varphi = c_*) = 1$.
125. Check line 42 at $j = 0$ or $r_j = 0$: we set $u_0 := 0$, and $u_n \le \sum_{i=0}^{q_0 - 1} u_m(\tau^{im} x) + u_{r_0}(\tau^{n - r_0} x)$ holds cleanly.
126. Check line 49 index bijection: if $0 \le k \le n - m$, write $k = i m + j$ ($0 \le j < m$); then $i m + m = k + m - j \le n - j$, so $i \le \lfloor (n-j)/m \rfloor - 1 = q_j - 1$.
127. Conversely, $i \le q_j - 1$ implies $(i + 1) m \le n - j$, so $k = i m + j \le n - m$, confirming the exact bijection.
128. Check line 73 measurability: $L_{\mathrm{good}}(x)$ is not even needed to be integrated directly—line 91 bounds $u_n(x)$ a.s. by an explicit measurable function of $x$!
129. Check line 73 overshoot: since $i_r \le n - N$ and $k_r \le N$, $i_{r+1} = i_r + k_r \le n$, so the greedy cover never exceeds $n$.
130. Check line 86 distinctness of Case B indices: the indices $i_0 < i_1 < \dots < i_{R-1}$ are strictly increasing inside $\{0, \dots, n - 1\}$, so each $j$ with $\tau^j x \in B_N^c$ is counted at most once.
131. Check line 87 count of Case C indices: $i_r > n - N$ and $i_r \le n - 1$ allows at most $N - 1 < N$ distinct integers $i_r$.
132. Check line 89 when $n - N - \sum_{j=0}^{n-1} \mathbf{1}_{B_N^c}(\tau^j x) < 0$: since $L_{\mathrm{good}}(x) \ge 0$, the inequality $L_{\mathrm{good}}(x) \ge n - N - \sum \mathbf{1}_{B_N^c}(\tau^j x)$ STILL holds automatically!
133. Check line 97 bound $-c \le M$: since $\alpha_M = \max(\alpha, -M) \ge -M$ and $\varepsilon > 0$, $c = \alpha_M + \varepsilon > -M$, so $-c < M$.
134. Check line 108 identity: if $X_n \ge X$, RHS $= (X_n - X) + 0 = |X_n - X|$; if $X_n < X$, RHS $= (X_n - X) + 2(X - X_n) = X - X_n = |X_n - X|$.
135. Check the additive special case $f_n = \sum_{k=0}^{n-1} f_1 \circ \tau^k$: here $u_n \equiv 0$, $\gamma = \mathbf{E}[f_1]$, recovering the classical pointwise ergodic theorem.
136. Check the degenerate deterministic case $f_n = -n^2$: subadditive since $-(m+n)^2 \le -m^2 - n^2$, $\gamma = -\infty$, and $f_n / n = -n \to -\infty$ a.s.
137. Check $f_n$ bounded below by $-K n$: then $\gamma \ge -K > -\infty$, so both a.s. and $L^1$ convergence hold.
138. Check measurability of $B_N$: $B_N = \bigcup_{k=1}^N \{u_k \le k c\}$ is a finite union of $\mathcal{B}$-measurable sets.
139. Check line 17 integrability: $f_n \in L^1$ and $S_n \in L^1$ imply $u_n \in L^1(\mu)$ for all $n \ge 1$.
140. Check line 55 ergodicity of $\tau$: note $\tau^m$ was NEVER assumed ergodic—only ergodicity of $\tau$ itself was used in line 55!
141. Check line 90 sign: $c \le 0$ was explicitly enforced in line 63 (after line 62 disposed of $c > 0$).
142. Check line 102 limit: $\gamma_u \le \max(\alpha, -M)$ for all $M > 0$; if $\alpha = -\infty$ then $\gamma_u \le -M$ for all $M$, contradicting $\gamma_u > -\infty$, so $\alpha > -\infty$ and picking $M > -\alpha$ gives $\gamma_u \le \alpha$.
143. Check that both $\gamma = -\infty$ (line 58) and $\gamma > -\infty$ (lines 104, 114, 116) are completely covered.
144. Thus $\lim_{n \to \infty} \frac{f_n}{n} = \gamma$ a.s., and in $L^1(\mu)$ whenever $\gamma > -\infty$.
145. This completes the proof.
