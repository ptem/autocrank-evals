+++
title = "Strong convergence of a regular spectral sequence from an exhaustive complete Hausdorff filtration"
kind = "claim"
+++

## Statement

Let $(C^\bullet, d)$ be a cochain complex of abelian groups equipped with a decreasing filtration $\{F^p C^\bullet\}_{p \in \mathbb{Z}}$ such that: (i) $F^p C^\bullet = C^\bullet$ for all $p \le 0$; (ii) $C^n \to \varprojlim_{p \ge 0} (C^n / F^p C^n)$ is an isomorphism for every $n \in \mathbb{Z}$; and (iii) the associated spectral sequence $(E_r^{p, q}, d_r)$ is regular, meaning that for every $(p, q) \in \mathbb{Z}^2$ there exists $r_0(p, q) \ge 1$ such that $d_r^{p, q} = 0$ for all $r \ge r_0(p, q)$. Then $(E_r^{p, q}, d_r)$ converges strongly to $H^*(C)$: $F^p H^n(C)$ is exhaustive, Hausdorff, and complete, and $\mathrm{gr}^p H^{p+q}(C) \cong E_\infty^{p, q}$ for all $(p, q) \in \mathbb{Z}^2$.

## Proof

Stage 1 (Filtered cochain complex, cycle/boundary submodules, and spectral sequence construction).
1. Let $(C^\bullet, d)$ be a cochain complex of abelian groups with decreasing filtration $F^p C^n \supseteq F^{p+1} C^n$.
2. Assume (i) $F^p C^n = C^n$ for all $p \le 0$, (ii) $C^n \xrightarrow{\sim} \varprojlim_{p \ge 0} C^n / F^p C^n$, and (iii) for every $(p, q) \in \mathbb{Z}^2$ there exists $r_0(p, q) \ge 1$ with $d_r^{p, q} = 0$ for all $r \ge r_0(p, q)$.
3. Because $d(F^p C^n) \subseteq F^p C^{n+1}$, each $F^p C^\bullet$ is a subcomplex and $Q_m^\bullet := C^\bullet / F^m C^\bullet$ ($m \ge 0$) is a quotient complex.
4. Write $Z^n(K) := \ker(d|_{K^n})$ and $H^n(K) := Z^n(K) / d(K^{n-1})$ for any cochain complex $K^\bullet$.
5. Define $F^p H^n(C) := \operatorname{im}(H^n(F^p C) \to H^n(C)) = (Z^n(F^p C) + d C^{n-1}) / d C^{n-1}$.
6. For $p \le 0$, $F^p C = C$ gives $F^p H^n(C) = H^n(C)$, so the induced filtration $F^\bullet H^n(C)$ is exhaustive.
7. For $r \ge 0$ and $(p, q) \in \mathbb{Z}^2$ (setting $n := p + q$), define:
8. $Z_r^{p, q} := \{x \in F^p C^n : dx \in F^{p+r} C^{n+1}\}$ and $B_r^{p, q} := d(F^{p-r} C^{n-1}) \cap F^p C^n$.
9. Note $B_0^{p, q} \subseteq B_1^{p, q} \subseteq \dots \subseteq Z^n(F^p C) \subseteq \dots \subseteq Z_1^{p, q} \subseteq Z_0^{p, q} = F^p C^n$.
10. Set $Z_\infty^{p, q} := \bigcap_{r \ge 0} (Z_r^{p, q} + F^{p+1} C^n)$ and $B_\infty^{p, q} := \bigcup_{r \ge 0} (B_r^{p, q} + F^{p+1} C^n)$.
11. Define $E_0^{p, q} := F^p C^n / F^{p+1} C^n$, $E_r^{p, q} := (Z_r^{p, q} + F^{p+1} C^n) / (B_{r-1}^{p, q} + F^{p+1} C^n)$ ($r \ge 1$), and $E_\infty^{p, q} := Z_\infty^{p, q} / B_\infty^{p, q}$.
12. Since $Z_r^{p, q} \cap F^{p+1} C^n = Z_{r-1}^{p+1, q-1}$, the second isomorphism theorem gives $E_r^{p, q} \cong Z_r^{p, q} / (Z_{r-1}^{p+1, q-1} + B_{r-1}^{p, q})$.
13. Define $d_r^{p, q} : E_r^{p, q} \to E_r^{p+r, q-r+1}$ by $d_r^{p, q}([x]) := [dx]$ ($x \in Z_r^{p, q}$).
14. Well-definedness: $dx \in F^{p+r} C^{n+1}$ with $d(dx) = 0$ lies in $Z_r^{p+r, q-r+1}$; $d(B_{r-1}^{p, q}) = 0$; and $d(Z_{r-1}^{p+1, q-1}) \subseteq d(F^{p+1} C^n) \cap F^{p+r} C^{n+1} = B_{r-1}^{p+r, q-r+1}$.
15. Compute $\ker(d_r^{p, q})$: $[x] \in \ker(d_r^{p, q})$ iff $dx \in Z_{r-1}^{p+r+1, q-r} + B_{r-1}^{p+r, q-r+1} \subseteq F^{p+r+1} C^{n+1} + d(F^{p+1} C^n)$.
16. Writing $dx = u + dw$ ($u \in F^{p+r+1} C^{n+1}$, $w \in F^{p+1} C^n$) sets $x' := x - w \in Z_{r+1}^{p, q}$ with $w \in Z_{r-1}^{p+1, q-1}$ (as $dw = dx - u \in F^{p+r} C^{n+1}$).
17. Thus $\ker(d_r^{p, q}) = (Z_{r+1}^{p, q} + Z_{r-1}^{p+1, q-1} + B_{r-1}^{p, q}) / (Z_{r-1}^{p+1, q-1} + B_{r-1}^{p, q})$.
18. In particular, $d_r^{p, q} = 0$ implies EVERY $x \in Z_r^{p, q}$ decomposes as $x = x' + w$ ($x' \in Z_{r+1}^{p, q}, w \in F^{p+1} C^n$), so $Z_r^{p, q} + F^{p+1} C^n = Z_{r+1}^{p, q} + F^{p+1} C^n$!
19. Also $\operatorname{im}(d_r^{p-r, q+r-1}) = (B_r^{p, q} + Z_{r-1}^{p+1, q-1}) / (Z_{r-1}^{p+1, q-1} + B_{r-1}^{p, q})$, since $d(Z_r^{p-r, q+r-1}) = B_r^{p, q}$.
20. By the modular law ($B_r^{p, q} \subseteq Z_{r+1}^{p, q}$ and $Z_{r+1}^{p, q} \cap Z_{r-1}^{p+1, q-1} = Z_r^{p+1, q-1}$), $H(E_r^{p, q}, d_r) \cong E_{r+1}^{p, q}$.
Stage 2 (Stabilization of $B_\infty^{p, q}$, unconditional injection $\phi^{p, q}$, and inverse-limit exact sequences).
21. For $r \ge \max(0, p)$, $p - r \le 0$ gives $F^{p-r} C^{n-1} = C^{n-1}$ (line 2(i)), so $B_r^{p, q} = d C^{n-1} \cap F^p C^n$.
22. Therefore $B_\infty^{p, q} = (d C^{n-1} \cap F^p C^n) + F^{p+1} C^n$.
23. By the third and second isomorphism theorems on line 5, $\mathrm{gr}^p H^n(C) = F^p H^n(C) / F^{p+1} H^n(C) \cong Z^n(F^p C) / (Z^n(F^{p+1} C) + (d C^{n-1} \cap F^p C^n))$.
24. Define $\phi^{p, q} : \mathrm{gr}^p H^n(C) \to E_\infty^{p, q}$ ($n = p + q$) by $\phi^{p, q}([z]) := [z]$ for $z \in Z^n(F^p C) \subseteq Z_\infty^{p, q}$.
25. Well-defined: $Z^n(F^{p+1} C) + (d C^{n-1} \cap F^p C^n) \subseteq F^{p+1} C^n + (d C^{n-1} \cap F^p C^n) = B_\infty^{p, q}$.
26. Injective: if $z \in Z^n(F^p C)$ satisfies $z = u + dw$ ($u \in F^{p+1} C^n$, $dw \in d C^{n-1} \cap F^p C^n$), then $du = dz - d^2 w = 0$, so $u \in Z^n(F^{p+1} C)$ and $[z] = 0$ in $\mathrm{gr}^p H^n(C)$.
27. Thus $\phi^{p, q} : \mathrm{gr}^p H^n(C) \hookrightarrow E_\infty^{p, q}$ is unconditionally injective.
28. For every $p \ge 0$ and $m \ge p$, define the quotient complex $Q_{p, m}^\bullet := F^p C^\bullet / F^m C^\bullet$ (noting $Q_{0, m} = Q_m$ since $F^0 C = C$).
29. Every projection $\pi_{p, m} : Q_{p, m+1}^n \twoheadrightarrow Q_{p, m}^n$ is surjective, and $0 \to Q_{p, m}^n \to Q_m^n \to Q_p^n \to 0$ is exact.
30. Taking left-exact $\varprojlim_{m \ge p}$ and using $C^n \xrightarrow{\sim} \varprojlim_m Q_m^n$ (line 2(ii)) gives $F^p C^n = \ker(C^n \to Q_p^n) \xrightarrow{\sim} \varprojlim_{m \ge p} Q_{p, m}^n$.
31. Now derive the exact inverse-limit cohomology sequence for any fixed $p \ge 0$ (including $p = 0$, $F^0 C = C$):
32. Define $\Delta_p : \prod_{m \ge p} Q_{p, m}^\bullet \to \prod_{m \ge p} Q_{p, m}^\bullet$ by $(\Delta_p(a))_m := a_m - \pi_{p, m}(a_{m+1})$.
33. Since every $\pi_{p, m}$ is surjective (line 29), $\Delta_p$ is surjective in every degree (inductively lifting $a_{m+1}$ from $a_p = 0$).
34. Since $\ker(\Delta_p) = \varprojlim_{m \ge p} Q_{p, m}^\bullet \cong F^p C^\bullet$ (line 30), we obtain a short exact sequence of cochain complexes:
35. $0 \to F^p C^\bullet \to \prod_{m \ge p} Q_{p, m}^\bullet \xrightarrow{\Delta_p} \prod_{m \ge p} Q_{p, m}^\bullet \to 0$.
36. Because direct products in $\mathbf{Ab}$ are exact, $H^n(\prod_{m \ge p} Q_{p, m}^\bullet) \cong \prod_{m \ge p} H^n(Q_{p, m})$.
37. Taking the long exact sequence in cohomology of line 35 yields for every $p \ge 0$ and $n \in \mathbb{Z}$:
38. $0 \to \varprojlim^1_{m \ge p} H^{n-1}(Q_{p, m}) \to H^n(F^p C) \xrightarrow{\Theta_p^n} \varprojlim_{m \ge p} H^n(Q_{p, m}) \to 0$.
39. Here $\varprojlim^1_{m \ge p} A_m := \operatorname{coker}(\Delta_* : \prod_{m \ge p} A_m \to \prod_{m \ge p} A_m)$ for any inverse system $\{A_m, f_m : A_{m+1} \to A_m\}_{m \ge p}$.
40. At $p = 0$, line 38 reads $0 \to \varprojlim^1_{m \ge 0} H^{n-1}(Q_m) \to H^n(C) \xrightarrow{\Theta_0^n} \varprojlim_{m \ge 0} H^n(Q_m) \to 0$.
41. From $0 \to F^m C \to C \to Q_m \to 0$, exactness gives $F^m H^n(C) = \operatorname{im}(H^n(F^m C) \to H^n(C)) = \ker(q_m : H^n(C) \to H^n(Q_m))$.
42. Therefore $\bigcap_{m \ge 0} F^m H^n(C) = \ker(\Theta_0^n) \cong \varprojlim^1_{m \ge 0} H^{n-1}(Q_m)$.
Stage 3 (Inline proof of the stabilizing-image criterion for $\varprojlim^1 = 0$).
43. Let $\{A_m, f_m : A_{m+1} \to A_m\}_{m \ge 0}$ be an inverse system of abelian groups, and write $f_{m, N} : A_N \to A_m$ ($N \ge m$) for the composite transition map.
44. Set $I_{m, N} := \operatorname{im}(f_{m, N}) \subseteq A_m$ ($N \ge m$), which forms a decreasing chain $A_m = I_{m, m} \supseteq I_{m, m+1} \supseteq \dots$.
45. Assume the image-stabilization condition: for every $m \ge 0$, there exists $M(m) \ge m$ such that $I_{m, N} = I_{m, M(m)}$ for all $N \ge M(m)$.
46. Define the stable image $A'_m := I_{m, M(m)} = \bigcap_{N \ge m} I_{m, N} \subseteq A_m$ and quotient $B_m := A_m / A'_m$.
47. First verify $f_m(A'_{m+1}) = A'_m$ (surjective transitions on $\{A'_m\}$!):
48. Pick $N \ge \max(M(m), M(m+1))$; then $f_m(A'_{m+1}) = f_m(I_{m+1, N}) = f_m(f_{m+1, N}(A_N)) = f_{m, N}(A_N) = I_{m, N} = A'_m$.
49. Because $f_m : A'_{m+1} \twoheadrightarrow A'_m$ is surjective for all $m$, $\Delta_{A'} : \prod A'_m \to \prod A'_m$ is surjective (setting $x_0 = 0$ and lifting $x_{m+1} \in A'_{m+1}$ with $f_m(x_{m+1}) = x_m - b_m$), so $\varprojlim^1_m A'_m = 0$.
50. Second verify $\varprojlim^1_m B_m = 0$ on the quotients $B_m = A_m / A'_m$:
51. For any $m \ge 0$ and $N := M(m)$, $f_{m, N}(A_N) = I_{m, M(m)} = A'_m$, so the induced map $\bar{f}_{m, M(m)} : B_{M(m)} \to B_m$ is ZERO!
52. Given any sequence $(c_m)_{m \ge 0} \in \prod_{m \ge 0} B_m$, define $y_m := \sum_{j=m}^{M(m)-1} \bar{f}_{m, j}(c_j) \in B_m$ (a FINITE sum, taking $0$ if $M(m) = m$).
53. Since $\bar{f}_{m, j} = 0$ for all $j \ge M(m)$, adding any higher terms $j \ge M(m)$ leaves $y_m$ unchanged: $y_m = \sum_{j=m}^{K} \bar{f}_{m, j}(c_j)$ for every $K \ge M(m)$.
54. Pick $K := \max(M(m), M(m+1))$ and compute $y_m - \bar{f}_m(y_{m+1})$:
55. $\bar{f}_m(y_{m+1}) = \bar{f}_m\!\left(\sum_{j=m+1}^K \bar{f}_{m+1, j}(c_j)\right) = \sum_{j=m+1}^K \bar{f}_{m, j}(c_j)$.
56. Subtracting from $y_m = c_m + \sum_{j=m+1}^K \bar{f}_{m, j}(c_j)$ gives $y_m - \bar{f}_m(y_{m+1}) = c_m$ for every $m \ge 0$!
57. Thus $\Delta_B : \prod B_m \to \prod B_m$ is surjective, proving $\varprojlim^1_m B_m = 0$.
58. From $0 \to \prod A'_m \to \prod A_m \to \prod B_m \to 0$, the snake lemma applied to $\Delta$ gives an exact sequence:
59. $\varprojlim^1_m A'_m \to \varprojlim^1_m A_m \to \varprojlim^1_m B_m \to 0$.
60. Since $\varprojlim^1_m A'_m = 0$ (line 49) and $\varprojlim^1_m B_m = 0$ (line 57), we conclude $\varprojlim^1_m A_m = 0$!
61. Record also from line 48 that for any stabilizing system $\{A_m\}$, the natural map $\varprojlim_m A_m = \varprojlim_m A'_m \twoheadrightarrow A'_k$ is SURJECTIVE onto every stable image $A'_k$ (by lifting inductively along the surjections $A'_{m+1} \twoheadrightarrow A'_m$!).
Stage 4 (Proving image stabilization of $\{H^k(Q_{p, m})\}_{m \ge p}$ from regularity of $(E_r, d_r)$).
62. Fix an arbitrary integer $p_0 \ge 0$ and an arbitrary cohomological degree $k \in \mathbb{Z}$ (both $p_0 = 0$ and $p_0 = p$ are treated uniformly!).
63. Consider the inverse system $A_m := H^k(Q_{p_0, m})$ for $m \ge p_0$, with transition maps $\psi_{m, N} : A_N \to A_m$ ($N \ge m \ge p_0$) and images $I_{m, N} := \operatorname{im}(\psi_{m, N}) \subseteq A_m$.
64. Claim: for EVERY $m \ge p_0$, there exists $M(m) \ge m$ such that $I_{m, N} = I_{m, M(m)}$ for all $N \ge M(m)$.
65. Prove line 64 by induction on $t := m - p_0 \ge 0$.
66. Base case $t = 0$ ($m = p_0$): $Q_{p_0, p_0} = F^{p_0} C / F^{p_0} C = 0$, so $A_{p_0} = 0$, $I_{p_0, N} = 0$ for all $N \ge p_0$, and $M(p_0) := p_0$ works.
67. Inductive step: let $m > p_0$ and assume $M(m - 1) \ge m - 1$ satisfies $I_{m-1, N} = I_{m-1, M(m-1)}$ for all $N \ge M(m - 1)$.
68. Consider the short exact sequence of quotient complexes $0 \to Q_{m-1, m}^\bullet \xrightarrow{\iota} Q_{p_0, m}^\bullet \xrightarrow{\pi} Q_{p_0, m-1}^\bullet \to 0$.
69. Its long exact sequence in cohomology yields $\dots \to H^k(Q_{m-1, m}) \xrightarrow{\iota_*} A_m \xrightarrow{\pi_*} A_{m-1} \to \dots$.
70. Set $K_m := \ker(\pi_* : A_m \to A_{m-1}) = \operatorname{im}(\iota_* : H^k(Q_{m-1, m}) \to A_m)$.
71. For every $N \ge m$, because $\pi_* \circ \psi_{m, N} = \psi_{m-1, N}$, the restriction $\pi_*|_{I_{m, N}}$ maps $I_{m, N}$ SURJECTIVELY onto $I_{m-1, N}$, with kernel $I_{m, N} \cap K_m$.
72. Identify the kernel $I_{m, N} \cap K_m \subseteq A_m$ explicitly in terms of the almost-cycles $Z_{N - m + 1}^{m-1, k - m + 1}$:
73. Let $c \in I_{m, N} \cap K_m$. Since $c \in I_{m, N}$, $c$ is represented modulo $F^m C^k$ by some $x \in F^{p_0} C^k$ with $dx \in F^N C^{k+1}$.
74. Since $c \in K_m = \ker(\pi_*)$, the image of $x$ in $H^k(Q_{p_0, m-1})$ is $0$, meaning $x = dy + z$ for some $y \in F^{p_0} C^{k-1}$ and $z \in F^{m-1} C^k$.
75. Observe that $z = x - dy \in F^{m-1} C^k$ has $dz = dx - d^2 y = dx \in F^N C^{k+1}$!
76. Moreover, in $H^k(Q_{p_0, m})$, $[z] = [x - dy] = [x] = c$ (because $y \in F^{p_0} C^{k-1}$ makes $dy$ a coboundary in $Q_{p_0, m}$!).
77. By line 8, $z \in F^{m-1} C^k$ with $dz \in F^N C^{k+1}$ means precisely $z \in Z_{N - m + 1}^{m-1, k - m + 1}$!
78. Conversely, ANY $z \in Z_{N - m + 1}^{m-1, k - m + 1}$ lies in $F^{m-1} C^k \subseteq F^{p_0} C^k$ with $dz \in F^N C^{k+1}$.
79. Thus $z$ defines a cocycle in $Q_{p_0, N}^k$ whose image in $A_m$ lies in $I_{m, N}$ AND vanishes in $Q_{p_0, m-1}^k$ (hence lies in $K_m$).
80. Let $\eta_m : Z_1^{m-1, k - m + 1} \to K_m \subseteq A_m$ send $z$ to its cohomology class $[z \bmod F^m C^k] \in A_m$.
81. Lines 73-79 prove the exact identity for EVERY $N \ge m$:
82. $I_{m, N} \cap K_m = \eta_m\!\left(Z_{N - m + 1}^{m-1, k - m + 1}\right)$!
83. Notice that $\eta_m$ vanishes identically on $F^m C^k$ (since classes in $A_m = H^k(F^{p_0} C / F^m C)$ are taken modulo $F^m C^k$).
84. Hence if $z_1 \in Z_r^{m-1, k-m+1}$ and $z_2 \in Z_{r+1}^{m-1, k-m+1}$ satisfy $z_1 - z_2 \in F^m C^k$, then $\eta_m(z_1) = \eta_m(z_2)$.
85. Now invoke the regularity hypothesis (line 2(iii)) at the single bidegree $(p', q') := (m - 1,\; k - m + 1)$:
86. There exists $r_0 := r_0(m - 1, k - m + 1) \ge 1$ such that $d_r^{m-1, k-m+1} = 0$ for all $r \ge r_0$.
87. By line 18, $d_r^{m-1, k-m+1} = 0$ implies $Z_r^{m-1, k-m+1} + F^m C^k = Z_{r+1}^{m-1, k-m+1} + F^m C^k$ for all $r \ge r_0$.
88. By induction on $r \ge r_0$, every $z_1 \in Z_{r_0}^{m-1, k-m+1}$ equals $z_2 + v$ with $z_2 \in Z_r^{m-1, k-m+1}$ and $v \in F^m C^k$.
89. Applying $\eta_m$ (which kills $v \in F^m C^k$, line 83) gives $\eta_m(z_1) = \eta_m(z_2)$, proving:
90. $\eta_m\!\left(Z_r^{m-1, k-m+1}\right) = \eta_m\!\left(Z_{r_0}^{m-1, k-m+1}\right)$ for EVERY $r \ge r_0$!
91. Setting $r := N - m + 1$ in lines 82 and 90 proves that $I_{m, N} \cap K_m$ is CONSTANT for all $N \ge m - 1 + r_0$!
92. Now define $M(m) := \max(M(m - 1),\; m - 1 + r_0) \ge m$, and fix any $N \ge M(m)$.
93. We already have $I_{m, N} \subseteq I_{m, M(m)}$; we prove the reverse inclusion $I_{m, M(m)} \subseteq I_{m, N}$.
94. Let $a \in I_{m, M(m)}$. Then $\pi_*(a) \in I_{m-1, M(m)} = I_{m-1, N}$ (by the inductive hypothesis, line 67, since $N \ge M(m) \ge M(m - 1)$).
95. By surjectivity of $\pi_* : I_{m, N} \twoheadrightarrow I_{m-1, N}$ (line 71), choose $b \in I_{m, N}$ such that $\pi_*(b) = \pi_*(a)$.
96. Since $b \in I_{m, N} \subseteq I_{m, M(m)}$, the difference $a - b$ lies in $I_{m, M(m)} \cap \ker(\pi_*) = I_{m, M(m)} \cap K_m$.
97. By line 91 (since $N \ge M(m) \ge m - 1 + r_0$), $I_{m, M(m)} \cap K_m = I_{m, N} \cap K_m \subseteq I_{m, N}$.
98. Hence $a - b \in I_{m, N}$; adding $b \in I_{m, N}$ gives $a = (a - b) + b \in I_{m, N}$!
99. Thus $I_{m, N} = I_{m, M(m)}$ for all $N \ge M(m)$, closing the induction and proving line 64!
100. Combining line 64 with Stage 3 (line 60) yields:
101. $\varprojlim^1_{m \ge p_0} H^k(Q_{p_0, m}) = 0$ for EVERY $p_0 \ge 0$ and EVERY $k \in \mathbb{Z}$!
Stage 5 (Deduction of Hausdorffness, completeness, and $\mathrm{gr}^p H^{p+q}(C) \xrightarrow{\sim} E_\infty^{p, q}$).
102. First specialize line 101 to $p_0 = 0$ and $k = n - 1$: $\varprojlim^1_{m \ge 0} H^{n-1}(Q_m) = 0$.
103. Substituting into line 40 proves that $\Theta_0^n : H^n(C) \xrightarrow{\sim} \varprojlim_{m \ge 0} H^n(Q_m)$ is an ISOMORPHISM for every $n \in \mathbb{Z}$.
104. By line 42, $\bigcap_{m \ge 0} F^m H^n(C) = \ker(\Theta_0^n) = 0$, proving $F^\bullet H^n(C)$ is Hausdorff!
105. Next prove completeness $H^n(C) \xrightarrow{\sim} \varprojlim_{m \ge 0} (H^n(C) / F^m H^n(C))$:
106. By line 41, $H^n(C) / F^m H^n(C) \cong J_m := \operatorname{im}(q_m : H^n(C) \to H^n(Q_m)) \subseteq H^n(Q_m)$.
107. By left-exactness of $\varprojlim_m$, the inclusions $J_m \hookrightarrow H^n(Q_m)$ induce an injection $\iota_\infty : \varprojlim_m J_m \hookrightarrow \varprojlim_m H^n(Q_m)$.
108. The canonical map $\gamma^n : H^n(C) \to \varprojlim_m J_m$ satisfies $\iota_\infty \circ \gamma^n = \Theta_0^n$.
109. Since $\Theta_0^n$ is injective (line 103), $\gamma^n$ is injective.
110. Since $\Theta_0^n$ is surjective (line 103) and $\iota_\infty$ is injective, for any $y \in \varprojlim_m J_m$ there exists $x \in H^n(C)$ with $\Theta_0^n(x) = \iota_\infty(y)$, forcing $\iota_\infty(\gamma^n(x)) = \iota_\infty(y)$ and hence $\gamma^n(x) = y$.
111. Thus $\gamma^n : H^n(C) \xrightarrow{\sim} \varprojlim_{m \ge 0} (H^n(C) / F^m H^n(C))$ is an isomorphism, proving completeness of $F^\bullet H^n(C)$!
112. Next prove surjectivity of $\phi^{p, q} : \mathrm{gr}^p H^n(C) \to E_\infty^{p, q}$ ($n = p + q$) for every $(p, q) \in \mathbb{Z}^2$.
113. If $p < 0$: by line 2(i), $F^p C = F^{p+1} C = C$, so $E_0^{p, q} = 0$, $E_\infty^{p, q} = 0$, and $\mathrm{gr}^p H^n(C) = 0$; $\phi^{p, q}$ is $0 \xrightarrow{\sim} 0$.
114. Fix $p \ge 0$ and take any element $[z_0] \in E_\infty^{p, q} = Z_\infty^{p, q} / B_\infty^{p, q}$ ($z_0 \in Z_\infty^{p, q} = \bigcap_{r \ge 0} (Z_r^{p, q} + F^{p+1} C^n)$).
115. Consider the stabilizing inverse system $A_m := H^n(Q_{p, m})$ for $m \ge p + 1$ (proved stabilizing at $p_0 = p, k = n$ in line 64!).
116. At level $m = p + 1$, $Q_{p, p+1}^\bullet = F^p C^\bullet / F^{p+1} C^\bullet$ has $H^n(Q_{p, p+1}) = E_1^{p, q} = (Z_1^{p, q} + F^{p+1} C^n) / (B_0^{p, q} + F^{p+1} C^n)$.
117. For every $N \ge p + 1$, check the image $I_{p+1, N} = \operatorname{im}(H^n(Q_{p, N}) \to H^n(Q_{p, p+1}))$:
118. Every $x \in Z_{N-p}^{p, q}$ defines a cocycle in $Q_{p, N}^n$ mapping to $[x] \in H^n(Q_{p, p+1})$, so $(Z_{N-p}^{p, q} + F^{p+1} C^n) / (B_0^{p, q} + F^{p+1} C^n) \subseteq I_{p+1, N}$.
119. Since $z_0 \in Z_\infty^{p, q} = \bigcap_{r \ge 0} (Z_r^{p, q} + F^{p+1} C^n)$, the class $\bar{c} := [z_0] \in H^n(Q_{p, p+1})$ lies in $I_{p+1, N}$ for EVERY $N \ge p + 1$.
120. Therefore $\bar{c}$ belongs to the stable image $A'_{p+1} = \bigcap_{N \ge p+1} I_{p+1, N}$ of the stabilizing system $\{H^n(Q_{p, m})\}_{m \ge p+1}$!
121. By line 61, the projection $\varprojlim_{m \ge p+1} H^n(Q_{p, m}) \twoheadrightarrow A'_{p+1}$ is SURJECTIVE.
122. Pick a compatible sequence $c = (c_m)_{m \ge p+1} \in \varprojlim_{m \ge p+1} H^n(Q_{p, m})$ with $c_{p+1} = \bar{c} = [z_0]$ in $H^n(Q_{p, p+1})$.
123. By line 38, $\Theta_p^n : H^n(F^p C) \twoheadrightarrow \varprojlim_{m \ge p} H^n(Q_{p, m})$ is surjective (in fact an isomorphism by line 101!).
124. Choose a global cocycle $z \in Z^n(F^p C)$ such that $\Theta_p^n([z]) = c$ (with $c_p = 0 \in H^n(Q_{p, p}) = 0$).
125. Comparing the $(p + 1)$-st coordinate gives $[z] = c_{p+1} = [z_0]$ in $H^n(Q_{p, p+1}) = (Z_1^{p, q} + F^{p+1} C^n) / (B_0^{p, q} + F^{p+1} C^n)$.
126. Equivalently, $z - z_0 \in B_0^{p, q} + F^{p+1} C^n = d(F^p C^{n-1}) + F^{p+1} C^n \subseteq B_\infty^{p, q}$ (line 22).
127. Thus $\phi^{p, q}([z]) = [z] = [z_0]$ in $E_\infty^{p, q}$, proving $\phi^{p, q}$ is SURJECTIVE!
128. Combining surjectivity (line 127) with injectivity (line 27) yields $\phi^{p, q} : \mathrm{gr}^p H^{p+q}(C) \xrightarrow{\sim} E_\infty^{p, q}$ for all $(p, q) \in \mathbb{Z}^2$.
129. Verify every auxiliary detail:
130. Check line 16: if $dx = u + dw$ with $u \in F^{p+r+1} C^{n+1}, w \in F^{p+1} C^n$, then $dw = dx - u \in F^{p+r} C^{n+1}$ (since $x \in Z_r^{p, q}$), so $w \in Z_{r-1}^{p+1, q-1}$ and $x' = x - w \in Z_{r+1}^{p, q}$.
131. Check line 20 modular law: since $B_r^{p, q} \subseteq Z^n(F^p C) \subseteq Z_{r+1}^{p, q}$, $Z_{r+1}^{p, q} \cap (Z_{r-1}^{p+1, q-1} + B_r^{p, q}) = (Z_{r+1}^{p, q} \cap Z_{r-1}^{p+1, q-1}) + B_r^{p, q} = Z_r^{p+1, q-1} + B_r^{p, q}$.
132. Check line 30 exactness: for fixed $p$, $0 \to Q_{p, m}^n \to Q_m^n \to Q_p^n \to 0$ holds for all $m \ge p$; taking $\varprojlim_{m \ge p}$ gives $0 \to \varprojlim Q_{p, m}^n \to C^n \to Q_p^n$, identifying $\varprojlim Q_{p, m}^n = \ker(C^n \to Q_p^n) = F^p C^n$.
133. Check line 33 surjectivity of $\Delta_p$: given $(b_m)_{m \ge p}$, set $a_p = 0$ and choose $a_{m+1}$ with $\pi_{p, m}(a_{m+1}) = a_m - b_m$, giving $a_m - \pi_{p, m}(a_{m+1}) = b_m$.
134. Check line 51 zero transition on $B_m$: for $x + A'_{M(m)} \in B_{M(m)}$, $f_{m, M(m)}(x) \in I_{m, M(m)} = A'_m$, so $\bar{f}_{m, M(m)}(x + A'_{M(m)}) = 0$ in $B_m$.
135. Check line 58 snake lemma: the vertical maps $\Delta_{A'}, \Delta_A, \Delta_B$ commute with $0 \to \prod A'_m \to \prod A_m \to \prod B_m \to 0$, giving the exact cokernel sequence of line 59.
136. Check line 61 surjectivity onto $A'_k$: given $a_k \in A'_k$, set $a_j := f_{j, k}(a_k)$ for $j < k$ and inductively pick $a_{m+1} \in A'_{m+1}$ with $f_m(a_{m+1}) = a_m$ for $m \ge k$ (using line 48).
137. Check line 68 exactness: $F^{p_0} C \supseteq F^{m-1} C \supseteq F^m C$ gives $0 \to F^{m-1} C / F^m C \to F^{p_0} C / F^m C \to F^{p_0} C / F^{m-1} C \to 0$ (third isomorphism theorem).
138. Check line 74 lift of $x$: $x \in F^{p_0} C^k$ mapping to $0$ in $H^k(Q_{p_0, m-1})$ means $x \bmod F^{m-1} C^k = d(y \bmod F^{m-1} C^{k-1})$ for some $y \in F^{p_0} C^{k-1}$, i.e. $x - dy \in F^{m-1} C^k$.
139. Check line 83: for $z_1, z_2 \in Z_1^{m-1, k-m+1}$ with $z_1 - z_2 \in F^m C^k$, $z_1 \equiv z_2 \pmod{F^m C^k}$, so they represent the identical cocycle in $Q_{p_0, m}^k$, hence $\eta_m(z_1) = \eta_m(z_2)$.
140. Check line 92 bound: $m - 1 + r_0 \ge m$ because $r_0 \ge 1$, so $M(m) = \max(M(m - 1), m - 1 + r_0) \ge m$.
141. Check line 118: if $x \in Z_{N-p}^{p, q}$, then $x \in F^p C^n$ and $dx \in F^N C^{n+1}$, so $x + F^N C^n \in Z^n(Q_{p, N})$ maps to $x + F^{p+1} C^n \in Z^n(Q_{p, p+1})$.
142. Check line 125: $H^n(Q_{p, p+1}) = Z^n(F^p C / F^{p+1} C) / B^n(F^p C / F^{p+1} C) = (Z_1^{p, q} + F^{p+1} C^n) / (B_0^{p, q} + F^{p+1} C^n)$.
143. Check degenerate case $C^\bullet = 0$: every group vanishes trivially.
144. Summarize all four strong-convergence conditions: exhaustiveness (line 6), Hausdorffness (line 104), completeness (line 111), and $\mathrm{gr}^p H^{p+q}(C) \xrightarrow{\sim} E_\infty^{p, q}$ (line 128).
145. This completes the proof.
