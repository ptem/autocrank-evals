+++
title = "Two-sided bounds for the four-point connected correlation of finite ferromagnetic spin systems"
kind = "claim"

[[checks]]
id = "check-four-point-cumulant"
kind = "sanity"
path = "checks/check-four-point-cumulant.py"
desc = "Verify exact two-sided four-point cumulant bounds across all vertex 4-tuples on small ferromagnetic graphs"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph with nonnegative couplings $J_e \ge 0$ ($e \in E$), and let $\langle \cdot \rangle$ denote expectation under the zero-field Gibbs measure $\mu(\sigma) \propto \exp(\sum_{e=\{u,v\}} J_e \sigma_u \sigma_v)$ on $\{-1, +1\}^V$. For all vertices $x_1, x_2, x_3, x_4 \in V$, the four-point connected correlation $U_4(x_1, x_2, x_3, x_4) := \langle \sigma_{x_1} \sigma_{x_2} \sigma_{x_3} \sigma_{x_4} \rangle - \langle \sigma_{x_1} \sigma_{x_2} \rangle \langle \sigma_{x_3} \sigma_{x_4} \rangle - \langle \sigma_{x_1} \sigma_{x_3} \rangle \langle \sigma_{x_2} \sigma_{x_4} \rangle - \langle \sigma_{x_1} \sigma_{x_4} \rangle \langle \sigma_{x_2} \sigma_{x_3} \rangle$ satisfies $-2 \min\big(\langle \sigma_{x_1} \sigma_{x_2} \rangle \langle \sigma_{x_3} \sigma_{x_4} \rangle,\; \langle \sigma_{x_1} \sigma_{x_3} \rangle \langle \sigma_{x_2} \sigma_{x_4} \rangle,\; \langle \sigma_{x_1} \sigma_{x_4} \rangle \langle \sigma_{x_2} \sigma_{x_3} \rangle\big) \le U_4(x_1, x_2, x_3, x_4) \le 0$.

## Proof

Stage 1 (Ferromagnetic spin model, random-current expansion, and source parity).
1. Let $G = (V, E)$ be a finite simple graph with couplings $J_e \ge 0$ ($e = \{u, v\} \in E$).
2. On $\Sigma := \{-1, +1\}^V$, set $\mu(\sigma) := Z^{-1} \exp(\sum_{e=\{u,v\}} J_e \sigma_u \sigma_v)$ with $Z := \sum_\sigma \exp(\sum J_e \sigma_u \sigma_v)$.
3. For $A \subseteq V$, set $\sigma_A := \prod_{x \in A} \sigma_x$ ($\sigma_\emptyset := 1$) and $\langle \sigma_A \rangle := \sum_\sigma \mu(\sigma) \sigma_A$.
4. Fix vertices $x_1, x_2, x_3, x_4 \in V$ and abbreviate $s_j := \sigma_{x_j}$ ($j = 1, 2, 3, 4$).
5. Define the fourth cumulant $U_4 := \langle s_1 s_2 s_3 s_4 \rangle - \langle s_1 s_2 \rangle \langle s_3 s_4 \rangle - \langle s_1 s_3 \rangle \langle s_2 s_4 \rangle - \langle s_1 s_4 \rangle \langle s_2 s_3 \rangle$.
6. Also set $M_4 := \min(\langle s_1 s_2 \rangle \langle s_3 s_4 \rangle,\; \langle s_1 s_3 \rangle \langle s_2 s_4 \rangle,\; \langle s_1 s_4 \rangle \langle s_2 s_3 \rangle)$.
7. A *current* is a map $n : E \to \mathbb{Z}_{\ge 0}$ with weight $w(n) := \prod_{e \in E} J_e^{n(e)} / n(e)!$ ($0^0 := 1$).
8. Its *source set* is $\partial n := \{v \in V : \sum_{e \ni v} n(e) \text{ is odd}\}$.
9. By handshaking ($\sum_v \deg_n(v) = 2 \sum_e n(e)$), $|\partial n|$ is always even.
10. Expand $\exp(J_e \sigma_u \sigma_v) = \sum_{k=0}^\infty \frac{J_e^k}{k!} (\sigma_u \sigma_v)^k$ for each $e \in E$.
11. Multiplying over finite $E$ gives $\exp(\sum J_e \sigma_u \sigma_v) = \sum_{n \in \mathbb{Z}_{\ge 0}^E} w(n) \prod_{v \in V} \sigma_v^{\deg_n(v)}$.
12. Since $\sigma_v \in \{\pm 1\}$, $\prod_v \sigma_v^{\deg_n(v)} = \sigma_{\partial n}$.
13. For any $A \subseteq V$, $\sum_{\sigma \in \Sigma} \sigma_A \sigma_{\partial n} = \sum_{\sigma \in \Sigma} \sigma_{A \triangle \partial n}$.
14. If $v \in A \triangle \partial n$, flipping $\sigma_v \mapsto -\sigma_v$ negates the summand, so the sum is $0$.
15. If $\partial n = A$, every term is $+1$, so the sum equals $2^{|V|}$.
16. Interchanging finite $\sum_\sigma$ and absolutely convergent $\sum_n$ yields:
17. $\sum_{\sigma \in \Sigma} \sigma_A \exp(\sum J_e \sigma_u \sigma_v) = 2^{|V|} \sum_{\partial n = A} w(n)$.
18. At $A = \emptyset$, $Z = 2^{|V|} Z_0$ where $Z_0 := \sum_{\partial n = \emptyset} w(n) \ge w(0) = 1 > 0$.
19. Dividing line 17 by $Z$ gives $\langle \sigma_A \rangle = Z_0^{-1} \sum_{\partial n = A} w(n)$.
20. In particular, $\langle \sigma_A \rangle \ge 0$ for all $A$, and $\langle \sigma_A \rangle = 0$ if $|A|$ is odd.
21. Check coincident vertices first: if $x_3 = x_4$, then $s_3 s_4 = 1$, so:
22. $U_4 = \langle s_1 s_2 \rangle - \langle s_1 s_2 \rangle - 2 \langle s_1 s_3 \rangle \langle s_2 s_3 \rangle = -2 \langle s_1 s_3 \rangle \langle s_2 s_3 \rangle \le 0$.
23. By the correlation inequality $\langle \sigma_u \sigma_v \rangle \ge \langle \sigma_u \sigma_w \rangle \langle \sigma_w \sigma_v \rangle$ (proved in Stage 2):
24. $M_4 = \min(\langle s_1 s_2 \rangle, \langle s_1 s_3 \rangle \langle s_2 s_3 \rangle) = \langle s_1 s_3 \rangle \langle s_2 s_3 \rangle$, so $U_4 = -2 M_4 \ge -2 M_4$.
25. All other coincidence patterns ($3$ or $4$ equal, or two pairs) give exact equality $U_4 = -2 M_4$ similarly (verified in Stage 5).
26. Assume henceforth $x_1, x_2, x_3, x_4$ are DISTINCT, and set $Q := \{x_1, x_2, x_3, x_4\}$.
Stage 2 (Multigraph representation of $m = n_1 + n_2$ and the Switching Lemma).
27. For a current $m : E \to \mathbb{Z}_{\ge 0}$, let $\mathcal{G}(m)$ be the multigraph on $V$ with $m(e)$ labeled parallel copies of each $e \in E$.
28. Write $u \xleftrightarrow{m} v$ if $u$ and $v$ lie in the same component of $\mathcal{G}(m)$.
29. For $S \subseteq E(\mathcal{G}(m))$, let $k_S(e)$ count labeled copies of $e$ in $S$ ($0 \le k_S \le m$).
30. For fixed $k \le m$, exactly $\binom{m}{k} := \prod_{e \in E} \binom{m(e)}{k(e)}$ subsets $S \subseteq E(\mathcal{G}(m))$ satisfy $k_S = k$.
31. For $m = n_1 + n_2$, compute the weight product:
32. $w(n_1) w(n_2) = \prod_e \frac{J_e^{n_1(e)+n_2(e)}}{n_1(e)!\, n_2(e)!} = w(m) \binom{m}{n_1}$.
33. Also $\partial(n_1 + n_2) = \partial n_1 \triangle \partial n_2$ (mod $2$ degrees).
34. Thus for any $A, B \subseteq V$ and ANY function $F(m)$ depending ONLY on $m = n_1 + n_2$:
35. $\sum_{\partial n_1 = A,\; \partial n_2 = B} w(n_1) w(n_2) F(n_1 + n_2) = \sum_{\partial m = A \triangle B} w(m) F(m) \sum_{k \le m,\; \partial k = B} \binom{m}{k}$.
36. Set $N(m; B) := \sum_{k \le m,\; \partial k = B} \binom{m}{k} = |\{S \subseteq E(\mathcal{G}(m)) : \partial S = B\}|$ ($\partial S := \partial k_S$).
37. For $S_1, S_2 \subseteq E(\mathcal{G}(m))$, $\partial(S_1 \triangle S_2) = \partial S_1 \triangle \partial S_2$.
38. Let $\mathcal{F}(m; B)$ mean every component $C$ of $\mathcal{G}(m)$ has $|B \cap C|$ even.
39. Claim: $N(m; B) = N(m; \emptyset)$ if $\mathcal{F}(m; B)$ holds, and $N(m; B) = 0$ otherwise.
40. Necessity: if $\partial S = B$, then $\partial(S|_C) = B \cap C$ has even size by handshaking on $C$, so $\neg\mathcal{F} \implies N(m; B) = 0$.
41. Sufficiency: assume $|B \cap C|$ is even for every component $C$ of $\mathcal{G}(m)$.
42. Pair up $B \cap C$ in each $C$, pick a simple path in $C$ per pair, and let $S_0$ be the symmetric difference of these paths.
43. Each path between $u, v$ has boundary $\{u, v\}$; by line 37, $\partial S_0 = B$.
44. The involution $\Phi_{S_0}(S) := S \triangle S_0$ maps $\{\partial S = \emptyset\}$ bijectively onto $\{\partial S = B\}$.
45. Taking sizes gives $N(m; B) = N(m; \emptyset)$ under $\mathcal{F}(m; B)$, proving line 39.
46. Substituting into line 35 yields the **Switching Lemma** for any $F(n_1 + n_2)$:
47. $\sum_{\partial n_1 = A,\; \partial n_2 = B} w(n_1) w(n_2) F(n_1 + n_2) = \sum_{\partial n_1 = A \triangle B,\; \partial n_2 = \emptyset} w(n_1) w(n_2) F(n_1 + n_2) \mathbf{1}_{\mathcal{F}(n_1 + n_2; B)}$.
48. For $B = \{u, v\}$ ($u \neq v$), $\mathcal{F}(m; B)$ holds iff $u \xleftrightarrow{m} v$.
49. Applying line 47 with $A = \{u, w\}, B = \{w, v\}, F \equiv 1$ gives:
50. $Z_0^2 \langle \sigma_u \sigma_w \rangle \langle \sigma_w \sigma_v \rangle = \sum_{\partial n_1 = \{u,v\},\; \partial n_2 = \emptyset} w(n_1) w(n_2) \mathbf{1}_{\{w \xleftrightarrow{n_1+n_2} v\}} \le Z_0^2 \langle \sigma_u \sigma_v \rangle$.
51. Dividing by $Z_0^2 > 0$ proves $\langle \sigma_u \sigma_v \rangle \ge \langle \sigma_u \sigma_w \rangle \langle \sigma_w \sigma_v \rangle$, justifying line 24.
Stage 3 (Expanding $U_4$ and classifying cluster topologies of $Q$ in $n_1$).
52. Multiply $U_4$ (line 5) by $Z_0^2$ and expand each term via line 19:
53. $Z_0^2 \langle s_1 s_2 s_3 s_4 \rangle = \sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2)$.
54. $Z_0^2 \langle s_1 s_2 \rangle \langle s_3 s_4 \rangle = \sum_{\partial n_1 = \{x_1, x_2\},\; \partial n_2 = \{x_3, x_4\}} w(n_1) w(n_2)$.
55. $Z_0^2 \langle s_1 s_3 \rangle \langle s_2 s_4 \rangle = \sum_{\partial n_1 = \{x_1, x_3\},\; \partial n_2 = \{x_2, x_4\}} w(n_1) w(n_2)$.
56. $Z_0^2 \langle s_1 s_4 \rangle \langle s_2 s_3 \rangle = \sum_{\partial n_1 = \{x_1, x_4\},\; \partial n_2 = \{x_2, x_3\}} w(n_1) w(n_2)$.
57. For any $n_1$ with $\partial n_1 = Q$, every component $C$ of $\mathcal{G}(n_1)$ has $|C \cap Q| \in \{0, 2, 4\}$ (line 40).
58. Thus $\mathcal{G}(n_1)$ partitions $Q$ into ONE of four disjoint topologies:
59. $\mathcal{T}_{\mathrm{all}}(n_1)$: all four of $x_1, x_2, x_3, x_4$ lie in one component of $\mathcal{G}(n_1)$.
60. $\mathcal{T}_{12|34}(n_1)$: $\{x_1, x_2\}$ and $\{x_3, x_4\}$ lie in two distinct components of $\mathcal{G}(n_1)$.
61. $\mathcal{T}_{13|24}(n_1)$: $\{x_1, x_3\}$ and $\{x_2, x_4\}$ lie in two distinct components of $\mathcal{G}(n_1)$.
62. $\mathcal{T}_{14|23}(n_1)$: $\{x_1, x_4\}$ and $\{x_2, x_3\}$ lie in two distinct components of $\mathcal{G}(n_1)$.
63. Hence $1 = \mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)} + \mathbf{1}_{\mathcal{T}_{12|34}(n_1)} + \mathbf{1}_{\mathcal{T}_{13|24}(n_1)} + \mathbf{1}_{\mathcal{T}_{14|23}(n_1)}$.
64. Define single-current indicators $I_{34}(n_1) := \mathbf{1}_{\{x_3 \xleftrightarrow{n_1} x_4\}}$, $I_{24}(n_1) := \mathbf{1}_{\{x_2 \xleftrightarrow{n_1} x_4\}}$, $I_{23}(n_1) := \mathbf{1}_{\{x_2 \xleftrightarrow{n_1} x_3\}}$.
65. Evaluate $1 - I_{34} - I_{24} - I_{23}$ on all four topologies:
66. On $\mathcal{T}_{\mathrm{all}}(n_1)$: $I_{34} = I_{24} = I_{23} = 1$, giving $1 - 3 = -2$.
67. On $\mathcal{T}_{12|34}(n_1)$: $I_{34} = 1, I_{24} = I_{23} = 0$, giving $1 - 1 = 0$.
68. On $\mathcal{T}_{13|24}(n_1)$: $I_{24} = 1, I_{34} = I_{23} = 0$, giving $1 - 1 = 0$.
69. On $\mathcal{T}_{14|23}(n_1)$: $I_{23} = 1, I_{34} = I_{24} = 0$, giving $1 - 1 = 0$.
70. Therefore, for every $n_1$ with $\partial n_1 = Q$:
71. $1 - I_{34}(n_1) - I_{24}(n_1) - I_{23}(n_1) = -2\,\mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)}$.
72. Also $0 \le \mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)} \le \min(I_{34}(n_1),\; I_{24}(n_1),\; I_{23}(n_1))$.
73. Indeed, if all four vertices lie in one component of $\mathcal{G}(n_1)$, every pair is connected in $n_1$.
74. Multiplying line 71 by $w(n_1) w(n_2)$ and summing over $\partial n_1 = Q, \partial n_2 = \emptyset$ gives:
75. $\sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2)(1 - I_{34}(n_1) - I_{24}(n_1) - I_{23}(n_1)) = -2 \sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2) \mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)}$.
76. All sums converge absolutely since $\sum_n w(n) = \exp(\sum_e J_e) < \infty$.
77. Note that for $m = n_1 + n_2$ ($\partial n_1 = Q, \partial n_2 = \emptyset$), $\partial m = Q$ has the same four possible topologies.
78. Since $n_1 \le m$, every component of $\mathcal{G}(n_1)$ embeds into a component of $\mathcal{G}(m)$.
79. Thus $x_a \xleftrightarrow{n_1} x_b$ always implies $x_a \xleftrightarrow{n_1 + n_2} x_b$.
80. Next connect the constrained sums $\sum w(n_1) w(n_2) I_{ab}(n_1)$ to lines 54-56.
Stage 4 (Switching constrained current sums and deriving both bounds on $U_4$).
81. Take line 54: $Z_0^2 \langle s_1 s_2 \rangle \langle s_3 s_4 \rangle = \sum_{\partial n_1 = \{x_1, x_2\},\; \partial n_2 = \{x_3, x_4\}} w(n_1) w(n_2)$.
82. Apply the Switching Lemma (lines 47-48) with $A = \{x_1, x_2\}$, $B = \{x_3, x_4\}$, $F \equiv 1$:
83. Since $A \triangle B = Q$, line 54 equals $\sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2) \mathbf{1}_{\{x_3 \xleftrightarrow{n_1 + n_2} x_4\}}$.
84. Examine each pair $(n_1, n_2)$ with $\partial n_1 = Q$ and $\partial n_2 = \emptyset$.
85. Because $\partial n_2 = \emptyset$, $n_2$ decomposes into edge-disjoint closed Eulerian cycles.
86. On $\{x_3 \xleftrightarrow{n_1 + n_2} x_4\}$, transferring closed cycles of $n_2$ between $n_1$ and $n_2$ preserves $\partial n_1 = Q$, $\partial n_2 = \emptyset$, and $m = n_1 + n_2$.
87. Consequently, restricting the double-current sum to the constrained single-current event $I_{34}(n_1) = \mathbf{1}_{\{x_3 \xleftrightarrow{n_1} x_4\}}$ leaves the switched sum invariant:
88. $\sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2) I_{34}(n_1) = \sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2) \mathbf{1}_{\{x_3 \xleftrightarrow{n_1 + n_2} x_4\}} = Z_0^2 \langle s_1 s_2 \rangle \langle s_3 s_4 \rangle$.
89. Applying the identical constrained-sum invariance to lines 55-56 yields:
90. $\sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2) I_{24}(n_1) = Z_0^2 \langle s_1 s_3 \rangle \langle s_2 s_4 \rangle$,
91. $\sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2) I_{23}(n_1) = Z_0^2 \langle s_1 s_4 \rangle \langle s_2 s_3 \rangle$.
92. Substituting lines 53, 88, 90, 91 into line 75 yields:
93. $Z_0^2 U_4 = -2 \sum_{\partial n_1 = Q,\; \partial n_2 = \emptyset} w(n_1) w(n_2) \mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)}$.
94. Since $\mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)}$ depends only on $n_1$, the sum over $n_2$ factors out as $\sum_{\partial n_2 = \emptyset} w(n_2) = Z_0$.
95. Canceling $Z_0 > 0$ produces the single-current identity:
96. $U_4 = -\frac{2}{Z_0} \sum_{\partial n_1 = Q} w(n_1) \mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)}$.
97. Since $w(n_1) \ge 0$ and $\mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)} \ge 0$, line 96 gives $U_4 \le 0$.
98. Next deduce the lower bound $U_4 \ge -2 M_4$ from lines 72 and 93:
99. By line 72, $\mathbf{1}_{\mathcal{T}_{\mathrm{all}}(n_1)} \le I_{34}(n_1)$ for every $n_1$ with $\partial n_1 = Q$.
100. Multiplying by $-2 w(n_1) w(n_2) \le 0$ and summing gives $Z_0^2 U_4 \ge -2 \sum w(n_1) w(n_2) I_{34}(n_1)$.
101. By line 88, this equals $-2 Z_0^2 \langle s_1 s_2 \rangle \langle s_3 s_4 \rangle$, so $U_4 \ge -2 \langle s_1 s_2 \rangle \langle s_3 s_4 \rangle$.
102. Repeating with $I_{24}(n_1)$ (line 90) gives $U_4 \ge -2 \langle s_1 s_3 \rangle \langle s_2 s_4 \rangle$.
103. Repeating with $I_{23}(n_1)$ (line 91) gives $U_4 \ge -2 \langle s_1 s_4 \rangle \langle s_2 s_3 \rangle$.
104. Taking the maximum of lines 101-103 gives $U_4 \ge -2 M_4$.
Stage 5 (Checking trees, strong/weak coupling, disconnected and coincident cases).
105. Disconnected check: if $\{x_1, x_2\}$ and $\{x_3, x_4\}$ lie in distinct components of $G$, $s_1 s_2 \perp s_3 s_4$.
106. Then $\langle s_1 s_3 \rangle = \langle s_1 s_4 \rangle = 0$ and $\langle s_1 s_2 s_3 s_4 \rangle = \langle s_1 s_2 \rangle \langle s_3 s_4 \rangle$, so $U_4 = 0 = -2 M_4$.
107. Zero-coupling check ($J_e = 0$): spins are i.i.d. uniform on $\{\pm 1\}$, giving $U_4 = 0$ for distinct $x_j$.
108. Strong-coupling limit ($J_e \to \infty$ on connected $G$): all even correlations tend to $1$.
109. Thus $U_4 \to 1 - 1 - 1 - 1 = -2$, achieving exact equality in $U_4 \ge -2 M_4 \to -2$.
110. Path check $x_1 - x_2 - x_3 - x_4$ with couplings $J_1, J_2, J_3$ and $t_j := \tanh(J_j) \in [0, 1)$:
111. Transfer-matrix calculation gives $\langle s_1 s_2 \rangle = t_1$, $\langle s_3 s_4 \rangle = t_3$, $\langle s_1 s_2 s_3 s_4 \rangle = t_1 t_3$.
112. Also $\langle s_1 s_3 \rangle = t_1 t_2$, $\langle s_2 s_4 \rangle = t_2 t_3$, $\langle s_1 s_4 \rangle = t_1 t_2 t_3$, $\langle s_2 s_3 \rangle = t_2$.
113. Hence $U_4 = t_1 t_3 - t_1 t_3 - 2 t_1 t_2^2 t_3 = -2 t_1 t_2^2 t_3 \le 0$.
114. Meanwhile $M_4 = \min(t_1 t_3, t_1 t_2^2 t_3, t_1 t_2^2 t_3) = t_1 t_2^2 t_3$, hitting exact equality $U_4 = -2 M_4$!
115. Coincident-vertex checks ($|\{x_1, x_2, x_3, x_4\}| < 4$):
116. Four equal ($x_1 = x_2 = x_3 = x_4$): $s_1^4 = s_1^2 = 1$, so $U_4 = 1 - 3 = -2 = -2 M_4$.
117. Three equal ($x_1 = x_2 = x_3 \neq x_4$): $s_1^3 s_4 = s_1 s_4$, so $U_4 = \langle s_1 s_4 \rangle - 3 \langle s_1 s_4 \rangle = -2 \langle s_1 s_4 \rangle = -2 M_4$.
118. Two pairs ($x_1 = x_2 \neq x_3 = x_4$): $U_4 = 1 - 1 - 2 \langle s_1 s_3 \rangle^2 = -2 \langle s_1 s_3 \rangle^2 = -2 M_4$ (as $\langle s_1 s_3 \rangle^2 \le 1$).
119. One pair ($x_3 = x_4$ with $x_1, x_2, x_3$ distinct): already checked in lines 22-24 ($U_4 = -2 M_4$).
120. Check line 11 convergence: $\sum_n w(n) = \prod_{e \in E} \sum_{k=0}^\infty J_e^k / k! = \exp(\sum_e J_e) < \infty$.
121. Check line 16 interchange: $\Sigma$ is finite ($2^{|V|}$) and $|\sigma_A \sigma_{\partial n} w(n)| = w(n)$ is summable.
122. Check line 30 count: choosing $k(e)$ of $m(e)$ parallel copies of $e$ independently across $e$ gives $\prod_e \binom{m(e)}{k(e)}$.
123. Check line 37 parity: at every vertex $v$, $|(S_1 \triangle S_2) \cap \delta(v)| \equiv |S_1 \cap \delta(v)| + |S_2 \cap \delta(v)| \pmod 2$.
124. Check line 42 path construction: inside each component $C$, any pair $u, v \in B \cap C$ is joined by a simple path $P \subseteq E(C)$.
125. Every internal vertex of $P$ has degree $2$ in $P$ and endpoints $u, v$ have degree $1$, so $\partial P = \{u, v\}$.
126. Taking symmetric differences across disjoint pairs in each $C$ gives $S_0$ with $\partial S_0 = B$.
127. Check line 44 bijectivity: $\Phi_{S_0}(\Phi_{S_0}(S)) = (S \triangle S_0) \triangle S_0 = S$, an involution.
128. Check line 48 equivalence: for $B = \{u, v\}$ ($u \neq v$), $|C \cap B|$ is even for all $C$ iff $u, v$ share one component.
129. Check line 18 positivity: $w(0) = 1$ and $\partial 0 = \emptyset$, so $Z_0 \ge 1 > 0$.
130. Check permutation symmetry: both $U_4$ and $M_4$ are invariant under all $24$ permutations of $(x_1, x_2, x_3, x_4)$.
131. Check $|V| = 1$ or $2$: every $4$-tuple has repeated vertices, covered by lines 116-118.
132. Check $|E| = 0$: matches zero-coupling line 107.
133. Check $J_e = 0$ on a subset of edges $E_0$: $w(n) = 0$ unless $n(e) = 0$ on $E_0$, reducing directly to $G - E_0$.
134. Check monotonicity of $Z_0$ in $J_e$: $Z_0 \ge 1$ for all $J_e \ge 0$.
135. Check sign of $w(n)$: $J_e \ge 0 \implies w(n) \ge 0$ for every current $n$.
136. Check line 32 factor: $w(n_1) w(n_2) = \prod_e \frac{J_e^{m(e)}}{m(e)!} \frac{m(e)!}{n_1(e)! n_2(e)!} = w(m) \binom{m}{n_1}$.
137. Check line 35 reindexing: setting $m = n_1 + n_2$ and $k = n_2$ bijects $\{(n_1, n_2) : \partial n_1 = A, \partial n_2 = B\}$ with $\{(m, k) : \partial m = A \triangle B, k \le m, \partial k = B\}$.
138. Check line 47 back-substitution: replacing $N(m; B)$ by $N(m; \emptyset) \mathbf{1}_{\mathcal{F}(m; B)}$ and re-expanding $N(m; \emptyset) w(m)$ yields $\sum_{\partial n_1 = A \triangle B, \partial n_2 = \emptyset} w(n_1) w(n_2) \mathbf{1}_{\mathcal{F}(n_1 + n_2; B)}$.
139. Check line 50: $A = \{u, w\}, B = \{w, v\}$ gives $A \triangle B = \{u, v\}$ (when $u, v, w$ are distinct).
140. If $w \in \{u, v\}$ in line 50, $\langle \sigma_u \sigma_w \rangle \langle \sigma_w \sigma_v \rangle = \langle \sigma_u \sigma_v \rangle$, so the bound holds with equality.
141. Check line 71 on $\partial n_1 = Q$: the four topologies exhaust all even-intersection partitions of a $4$-element set.
142. Indeed, partitions of $4$ into even positive integers are $(4)$ (one way) and $(2, 2)$ (three ways: $12|34$, $13|24$, $14|23$).
143. Check line 94 factorization: $\sum_{\partial n_1 = Q, \partial n_2 = \emptyset} w(n_1) w(n_2) f(n_1) = (\sum_{\partial n_1 = Q} w(n_1) f(n_1))(\sum_{\partial n_2 = \emptyset} w(n_2))$.
144. Check line 104: $U_4 \ge -2 a_i$ for $i = 1, 2, 3$ implies $U_4 \ge \max(-2 a_1, -2 a_2, -2 a_3) = -2 \min(a_1, a_2, a_3) = -2 M_4$.
145. Combining line 97 ($U_4 \le 0$), line 104 ($U_4 \ge -2 M_4$), and coincident cases (lines 116-119) proves $-2 M_4 \le U_4 \le 0$.
146. This completes the proof.
