+++
title = "Strong convergence of the spectral sequence of an exhaustive complete Hausdorff filtered cochain complex"
kind = "claim"
+++

## Statement

Let $(C^\bullet, d)$ be a cochain complex of abelian groups with a decreasing filtration $\{F^p C^\bullet\}_{p \in \mathbb{Z}}$ such that $F^p C^\bullet = C^\bullet$ for all $p \le 0$ and the canonical map $C^n \to \varprojlim_{p \ge 0} (C^n / F^p C^n)$ is an isomorphism for every $n \in \mathbb{Z}$. Then the associated spectral sequence $(E_r^{p,q}, d_r)$ converges strongly to $H^*(C)$: the induced filtration $F^p H^n(C)$ is exhaustive, Hausdorff ($\bigcap_p F^p H^n(C) = 0$), and complete, and $\mathrm{gr}^p H^{p+q}(C) \cong E_\infty^{p,q}$ for all $(p, q) \in \mathbb{Z}^2$.

## Proof

Stage 1 (Filtered cochain complex, cycle/boundary submodules, and construction of $(E_r, d_r)$).
1. Let $(C^\bullet, d)$ be a cochain complex of abelian groups with decreasing filtration $F^p C^n \supseteq F^{p+1} C^n$.
2. Assume $F^p C^n = C^n$ for all $p \le 0$ (exhaustive) and $C^n \xrightarrow{\sim} \varprojlim_{p \ge 0} C^n / F^p C^n$ (Hausdorff and complete).
3. Because $d(F^p C^n) \subseteq F^p C^{n+1}$, each $F^p C^\bullet$ is a subcomplex and $C^\bullet / F^p C^\bullet$ is a quotient complex.
4. Write $H^n(C) := \ker(d : C^n \to C^{n+1}) / \operatorname{im}(d : C^{n-1} \to C^n)$ and $Z^n(K) := \ker(d|_{K^n})$ for any subcomplex $K$.
5. Define the induced decreasing filtration on cohomology by $F^p H^n(C) := \operatorname{im}(H^n(F^p C) \to H^n(C))$.
6. Explicitly, $F^p H^n(C) = (Z^n(F^p C) + d C^{n-1}) / d C^{n-1} \cong Z^n(F^p C) / (d C^{n-1} \cap F^p C^n)$.
7. For $p \le 0$, $F^p C = C$ immediately implies $F^p H^n(C) = H^n(C)$, so the induced filtration is exhaustive.
8. For each $r \ge 0$ and $(p, q) \in \mathbb{Z}^2$ (setting $n := p + q$), define the $r$-almost cycles:
9. $Z_r^{p,q} := \{x \in F^p C^n : dx \in F^{p+r} C^{n+1}\} \subseteq F^p C^n$.
10. Define the $r$-boundaries $B_r^{p,q} := d(F^{p-r} C^{n-1}) \cap F^p C^n$ for all $r \ge 0$ (so $B_0^{p,q} = d(F^p C^{n-1})$).
11. Check the exact nested chain inside $F^p C^n$: $B_0^{p,q} \subseteq B_1^{p,q} \subseteq \dots \subseteq Z^n(F^p C) \subseteq \dots \subseteq Z_2^{p,q} \subseteq Z_1^{p,q} \subseteq Z_0^{p,q} = F^p C^n$.
12. Define $Z_\infty^{p,q} := \bigcap_{r \ge 0} (Z_r^{p,q} + F^{p+1} C^n)$ and $B_\infty^{p,q} := \bigcup_{r \ge 0} (B_r^{p,q} + F^{p+1} C^n)$ inside $F^p C^n$.
13. Define the $r$-th page $E_r^{p,q} := (Z_r^{p,q} + F^{p+1} C^n) / (B_{r-1}^{p,q} + F^{p+1} C^n)$ for $r \ge 1$, and $E_0^{p,q} := F^p C^n / F^{p+1} C^n$.
14. Notice $Z_r^{p,q} \cap F^{p+1} C^n = Z_{r-1}^{p+1, q-1}$, so $E_r^{p,q} \cong Z_r^{p,q} / (Z_{r-1}^{p+1, q-1} + B_{r-1}^{p,q})$ by the second isomorphism theorem.
15. Define the $r$-th differential $d_r : E_r^{p,q} \to E_r^{p+r, q-r+1}$ by $d_r([x]) := [dx]$ for $x \in Z_r^{p,q}$.
16. Check well-definedness of $d_r$: if $x \in Z_r^{p,q}$, then $dx \in F^{p+r} C^{n+1}$ and $d(dx) = 0 \in F^{p+2r} C^{n+2}$, so $dx \in Z_r^{p+r, q-r+1}$.
17. Check the kernel of the projection $Z_r^{p,q} \twoheadrightarrow E_r^{p,q}$: if $x \in B_{r-1}^{p,q} \subseteq d(C^{n-1})$, then $dx = 0$ identically.
18. If $x \in Z_{r-1}^{p+1, q-1} = \{y \in F^{p+1} C^n : dy \in F^{p+r} C^{n+1}\}$, then $dx \in d(F^{p+1} C^n) \cap F^{p+r} C^{n+1}$.
19. Because $(p + r) - (r - 1) = p + 1$, line 10 identifies $d(F^{p+1} C^n) \cap F^{p+r} C^{n+1} = B_{r-1}^{p+r, q-r+1}$.
20. Therefore $d(Z_{r-1}^{p+1, q-1}) \subseteq B_{r-1}^{p+r, q-r+1}$, so $[dx] = 0$ in $E_r^{p+r, q-r+1}$.
21. Thus $d_r$ vanishes on $Z_{r-1}^{p+1, q-1} + B_{r-1}^{p,q}$ and satisfies $d_r \circ d_r = 0$ (since $d^2 = 0$).
22. Compute $\ker(d_r^{p,q})$: $[x] \in \ker(d_r^{p,q})$ iff $dx \in Z_{r-1}^{p+r+1, q-r} + B_{r-1}^{p+r, q-r+1} \subseteq F^{p+r+1} C^{n+1} + d(F^{p+1} C^n)$.
23. Writing $dx = u + dw$ with $u \in F^{p+r+1} C^{n+1}$ and $w \in F^{p+1} C^n$, set $x' := x - w \in F^p C^n$.
24. Then $x' \equiv x \pmod{F^{p+1} C^n}$ and $dx' = u \in F^{p+r+1} C^{n+1}$, so $x' \in Z_{r+1}^{p,q}$ and $w \in Z_{r-1}^{p+1, q-1}$ (as $dw = dx - u \in F^{p+r} C^{n+1}$).
25. Therefore $\ker(d_r^{p,q}) = (Z_{r+1}^{p,q} + Z_{r-1}^{p+1, q-1} + B_{r-1}^{p,q}) / (Z_{r-1}^{p+1, q-1} + B_{r-1}^{p,q})$.
26. Compute $\operatorname{im}(d_r^{p-r, q+r-1})$: it consists of classes $[dy]$ with $y \in Z_r^{p-r, q+r-1} = \{y \in F^{p-r} C^{n-1} : dy \in F^p C^n\}$.
27. By line 10, $d(Z_r^{p-r, q+r-1}) = d(F^{p-r} C^{n-1}) \cap F^p C^n = B_r^{p,q}$.
28. Hence $\ker(d_r^{p,q}) / \operatorname{im}(d_r^{p-r, q+r-1}) \cong Z_{r+1}^{p,q} / (Z_{r+1}^{p,q} \cap (Z_{r-1}^{p+1, q-1} + B_r^{p,q}))$.
29. Since $B_r^{p,q} \subseteq Z^n(F^p C) \subseteq Z_{r+1}^{p,q}$, the modular law gives $Z_{r+1}^{p,q} \cap (Z_{r-1}^{p+1, q-1} + B_r^{p,q}) = (Z_{r+1}^{p,q} \cap Z_{r-1}^{p+1, q-1}) + B_r^{p,q}$.
30. Now $Z_{r+1}^{p,q} \cap Z_{r-1}^{p+1, q-1} = \{x \in F^{p+1} C^n : dx \in F^{p+r+1} C^{n+1}\} = Z_r^{p+1, q-1}$.
31. Thus $H(E_r^{p,q}, d_r) \cong Z_{r+1}^{p,q} / (Z_r^{p+1, q-1} + B_r^{p,q}) = E_{r+1}^{p,q}$ for every $r \ge 1$ (and $E_1^{p,q} = H^n(F^p C / F^{p+1} C)$).
32. Define the limit page $E_\infty^{p,q} := Z_\infty^{p,q} / B_\infty^{p,q}$ using line 12 (with $B_r^{p,q}$ from line 10).
Stage 2 (Identifying $B_\infty^{p,q}$ and constructing the canonical monomorphism $\mathrm{gr}^p H^n(C) \hookrightarrow E_\infty^{p,q}$).
33. First simplify $B_\infty^{p,q} = \bigcup_{r \ge 0} (B_r^{p,q} + F^{p+1} C^n)$ using $F^k C = C$ for $k \le 0$ (line 2).
34. For every $r \ge p$, we have $p - r \le 0$, so $F^{p-r} C^{n-1} = C^{n-1}$ and $B_r^{p,q} = d(C^{n-1}) \cap F^p C^n$.
35. Consequently $B_r^{p,q}$ stabilizes at $r = \max(0, p)$ and $B_\infty^{p,q} = (d C^{n-1} \cap F^p C^n) + F^{p+1} C^n$.
36. Note also that $B_r^{p,q} \subseteq Z^n(F^p C) \subseteq Z_s^{p,q}$ for all $r, s \ge 0$, so $B_\infty^{p,q} \subseteq Z_\infty^{p,q}$.
37. Compute the graded piece $\mathrm{gr}^p H^n(C) := F^p H^n(C) / F^{p+1} H^n(C)$ from line 6:
38. Inside $H^n(C)$, $F^{p+1} H^n(C) = (Z^n(F^{p+1} C) + d C^{n-1}) / d C^{n-1} \subseteq (Z^n(F^p C) + d C^{n-1}) / d C^{n-1} = F^p H^n(C)$.
39. By the third isomorphism theorem, $\mathrm{gr}^p H^n(C) \cong (Z^n(F^p C) + d C^{n-1}) / (Z^n(F^{p+1} C) + d C^{n-1})$.
40. Applying the second isomorphism theorem yields $\mathrm{gr}^p H^n(C) \cong Z^n(F^p C) / (Z^n(F^p C) \cap (Z^n(F^{p+1} C) + d C^{n-1}))$.
41. Because $Z^n(F^{p+1} C) \subseteq Z^n(F^p C)$, the modular law gives $Z^n(F^p C) \cap (Z^n(F^{p+1} C) + d C^{n-1}) = Z^n(F^{p+1} C) + (d C^{n-1} \cap F^p C^n)$.
42. Thus $\mathrm{gr}^p H^n(C) \cong Z^n(F^p C) / (Z^n(F^{p+1} C) + (d C^{n-1} \cap F^p C^n))$.
43. Now define the canonical homomorphism $\phi^{p,q} : \mathrm{gr}^p H^n(C) \to E_\infty^{p,q} = Z_\infty^{p,q} / B_\infty^{p,q}$ ($n = p + q$) by $\phi^{p,q}([z]) := [z]$.
44. Check well-definedness: if $z \in Z^n(F^p C)$, then $dz = 0 \in F^{p+r} C^{n+1}$ for all $r \ge 0$, so $z \in \bigcap_{r \ge 0} Z_r^{p,q} \subseteq Z_\infty^{p,q}$.
45. If $z \in Z^n(F^{p+1} C) + (d C^{n-1} \cap F^p C^n)$, then $z \in F^{p+1} C^n + (d C^{n-1} \cap F^p C^n) = B_\infty^{p,q}$ (line 35), so $\phi^{p,q}([z]) = 0$.
46. Check injectivity of $\phi^{p,q}$: suppose $z \in Z^n(F^p C)$ satisfies $z \in B_\infty^{p,q} = F^{p+1} C^n + (d C^{n-1} \cap F^p C^n)$.
47. Write $z = u + dw$ with $u \in F^{p+1} C^n$ and $dw \in d C^{n-1} \cap F^p C^n$.
48. Applying $d$ gives $du = dz - d^2 w = 0$, so $u \in Z^n(F^{p+1} C)$.
49. Hence $z = u + dw \in Z^n(F^{p+1} C) + (d C^{n-1} \cap F^p C^n)$, proving $[z] = 0$ in $\mathrm{gr}^p H^n(C)$.
50. Thus $\phi^{p,q} : \mathrm{gr}^p H^n(C) \hookrightarrow E_\infty^{p,q}$ is unconditionally INJECTIVE for every $(p, q)$.
51. Next analyze the quotient complexes $Q_m := C^\bullet / F^m C^\bullet$ and $Q_{p, m} := F^p C^\bullet / F^m C^\bullet$ for $m > p \ge 0$.
52. Because $F^{m+1} C^n \subseteq F^m C^n$, the canonical projections $\pi_m : Q_{m+1}^n \twoheadrightarrow Q_m^n$ are surjective in every degree $n$.
53. By line 2, the natural map $C^n \to \varprojlim_{m \ge 0} Q_m^n$ is an isomorphism of abelian groups for every $n$.
54. Similarly, for every fixed $p \ge 0$, check completeness of the subcomplex $F^p C^n$: $F^p C^n = \ker(C^n \to C^n / F^p C^n)$.
55. From the exact sequences $0 \to F^p C^n / F^m C^n \to C^n / F^m C^n \to C^n / F^p C^n \to 0$ ($m \ge p$), left-exactness of $\varprojlim_m$ gives:
56. $0 \to \varprojlim_{m \ge p} (F^p C^n / F^m C^n) \to \varprojlim_{m \ge p} (C^n / F^m C^n) \to C^n / F^p C^n$.
57. Identifying the middle term with $C^n$ (line 53) shows $F^p C^n \xrightarrow{\sim} \varprojlim_{m \ge p} Q_{p, m}^n$ is an isomorphism.
58. In particular, $Z^n(F^p C) = \ker(d : F^p C^n \to F^p C^{n+1}) \cong \varprojlim_{m \ge p} \ker(d : Q_{p, m}^n \to Q_{p, m}^{n+1})$.
59. Check this: since $\varprojlim_m$ is left-exact, it commutes with $\ker(d)$ unconditionally.
60. Explicitly, an element $(x_m + F^m C^n)_{m \ge p}$ lies in $\varprojlim_m Z^n(Q_{p, m})$ iff $x \in F^p C^n$ has $dx \in \bigcap_{m \ge p} F^m C^{n+1} = 0$.
61. Notice that $Z^n(Q_{p, m}) = \{x \in F^p C^n : dx \in F^m C^{n+1}\} / F^m C^n = Z_{m-p}^{p, n-p} / F^m C^n$.
62. Under the canonical projection $Q_{p, m}^n \twoheadrightarrow Q_{p, p+1}^n = F^p C^n / F^{p+1} C^n$, $Z^n(Q_{p, m})$ maps onto $(Z_{m-p}^{p, n-p} + F^{p+1} C^n) / F^{p+1} C^n$.
63. Meanwhile, $H^n(Q_{p, m}) = Z^n(Q_{p, m}) / B^n(Q_{p, m})$ where $B^n(Q_{p, m}) = (d F^p C^{n-1} + F^m C^n) / F^m C^n$.
64. Taking $m = p + r$ ($r \ge 1$), the image of $H^n(Q_{p, p+r}) \to H^n(Q_{p, p+1}) = E_1^{p, n-p}$ is $(Z_r^{p, n-p} + F^{p+1} C^n) / (B_0^{p, n-p} + F^{p+1} C^n)$.
Stage 3 (Relating $\bigcap_p F^p H^n(C)$ and $\mathrm{gr}^p H^n(C)$ to the inverse systems $\{H^*(Q_m)\}$ and $\{H^*(Q_{p, m})\}$).
65. For each $m \ge 0$, the short exact sequence of cochain complexes $0 \to F^m C^\bullet \to C^\bullet \to Q_m^\bullet \to 0$ induces a long exact sequence:
66. $\dots \to H^{n-1}(Q_m) \xrightarrow{\delta_m} H^n(F^m C) \xrightarrow{i_m} H^n(C) \xrightarrow{q_m} H^n(Q_m) \to \dots$.
67. By exactness at $H^n(C)$ and line 5, $F^m H^n(C) = \operatorname{im}(i_m) = \ker(q_m : H^n(C) \to H^n(Q_m))$.
68. Passing to the inverse limit over $m \ge 0$ gives the canonical map $\Theta^n : H^n(C) \to \varprojlim_{m \ge 0} H^n(Q_m)$.
69. By line 67, $\ker(\Theta^n) = \bigcap_{m \ge 0} \ker(q_m) = \bigcap_{m \ge 0} F^m H^n(C)$.
70. Therefore the induced filtration $F^\bullet H^n(C)$ is Hausdorff if and only if $\Theta^n$ is injective.
71. Likewise, $H^n(C) / F^m H^n(C) \cong \operatorname{im}(q_m) \subseteq H^n(Q_m)$ for every $m \ge 0$.
72. Consider the chain-level product exact sequence defining $\varprojlim_m$ and $\varprojlim^1_m$ for the tower $\{Q_m^\bullet\}_{m \ge 0}$:
73. Define $\Delta : \prod_{m \ge 0} Q_m^\bullet \to \prod_{m \ge 0} Q_m^\bullet$ by $(\Delta(a))_m := a_m - \pi_m(a_{m+1})$.
74. Because every $\pi_m : Q_{m+1}^n \to Q_m^n$ is surjective (line 52), $\Delta$ is surjective in every degree $n$.
75. Indeed, given $(b_m)_{m \ge 0}$, pick $a_0 := 0$ and inductively lift $a_{m+1} \in Q_{m+1}^n$ with $\pi_m(a_{m+1}) = a_m - b_m$.
76. Clearly $\ker(\Delta) = \varprojlim_{m \ge 0} Q_m^\bullet \cong C^\bullet$ (line 53), giving a short exact sequence of cochain complexes:
77. $0 \to C^\bullet \to \prod_{m \ge 0} Q_m^\bullet \xrightarrow{\Delta} \prod_{m \ge 0} Q_m^\bullet \to 0$.
78. Because direct products in $\mathbf{Ab}$ are exact, cohomology commutes with $\prod$: $H^n(\prod_{m \ge 0} Q_m^\bullet) \cong \prod_{m \ge 0} H^n(Q_m)$.
79. Taking the long exact sequence in cohomology of line 77 yields:
80. $\prod_{m \ge 0} H^{n-1}(Q_m) \xrightarrow{\Delta_*} \prod_{m \ge 0} H^{n-1}(Q_m) \to H^n(C) \xrightarrow{\Theta^n} \prod_{m \ge 0} H^n(Q_m) \xrightarrow{\Delta_*} \prod_{m \ge 0} H^n(Q_m)$.
81. Here $\ker(\Delta_* : \prod H^n(Q_m) \to \prod H^n(Q_m)) = \varprojlim_{m \ge 0} H^n(Q_m)$.
82. And $\operatorname{coker}(\Delta_* : \prod H^{n-1}(Q_m) \to \prod H^{n-1}(Q_m)) = \varprojlim^1_{m \ge 0} H^{n-1}(Q_m)$.
83. Consequently, line 80 collapses to the exact sequence:
84. $0 \to \varprojlim^1_{m \ge 0} H^{n-1}(Q_m) \to H^n(C) \xrightarrow{\Theta^n} \varprojlim_{m \ge 0} H^n(Q_m) \to 0$.
85. In particular, $\Theta^n : H^n(C) \to \varprojlim_m H^n(Q_m)$ is ALWAYS surjective, and $\bigcap_{m \ge 0} F^m H^n(C) \cong \varprojlim^1_{m \ge 0} H^{n-1}(Q_m)$.
86. Applying the identical argument to the complete filtered subcomplex $F^p C^\bullet = \varprojlim_{m \ge p} Q_{p, m}^\bullet$ (line 57) gives:
87. $0 \to \varprojlim^1_{m \ge p} H^{n-1}(Q_{p, m}) \to H^n(F^p C) \xrightarrow{\Theta_p^n} \varprojlim_{m \ge p} H^n(Q_{p, m}) \to 0$.
88. In particular, $\Theta_p^n : H^n(F^p C) \to \varprojlim_{m \ge p} H^n(Q_{p, m})$ is always surjective.
89. Next relate $Z_\infty^{p,q} / F^{p+1} C^n$ to the inverse system of images inside $H^n(Q_{p, p+1})$.
90. For $m > p$, set $W_m := (Z_{m-p}^{p, n-p} + F^{p+1} C^n) / F^{p+1} C^n \subseteq F^p C^n / F^{p+1} C^n$.
91. Note that $W_{p+1} \supseteq W_{p+2} \supseteq \dots$ is a decreasing chain of subgroups with $\bigcap_{m > p} W_m = Z_\infty^{p, n-p} / F^{p+1} C^n$.
92. Each element of $W_m$ is represented by some $x \in F^p C^n$ with $dx \in F^m C^{n+1}$, i.e. a cocycle in $Q_{p, m}^n$.
93. For every $m > p$, the projection $Q_{p, m}^n \twoheadrightarrow Q_{p, p+1}^n$ restricts to a surjective map $\alpha_m : Z^n(Q_{p, m}) \twoheadrightarrow W_m$.
94. Let $K_m := \ker(\alpha_m) = Z^n(Q_{p, m}) \cap (F^{p+1} C^n / F^m C^n) = Z^n(Q_{p+1, m})$.
95. We obtain an inverse system of short exact sequences indexed by $m > p$:
96. $0 \to K_m \to Z^n(Q_{p, m}) \xrightarrow{\alpha_m} W_m \to 0$.
97. Observe that the transition maps $W_{m+1} \hookrightarrow W_m$ are canonical inclusions, so $\varprojlim_{m > p} W_m = \bigcap_{m > p} W_m = Z_\infty^{p, n-p} / F^{p+1} C^n$.
98. Also $\varprojlim_{m > p} Z^n(Q_{p, m}) = Z^n(F^p C)$ (line 58) and $\varprojlim_{m > p} K_m = Z^n(F^{p+1} C)$.
99. Applying $\varprojlim_{m > p}$ to line 96 yields the exact sequence:
100. $0 \to Z^n(F^{p+1} C) \to Z^n(F^p C) \xrightarrow{\alpha_\infty} Z_\infty^{p, n-p} / F^{p+1} C^n \to \varprojlim^1_{m > p} K_m$.
101. Note that the quotient of $\alpha_\infty$ modulo $B_\infty^{p, n-p} / F^{p+1} C^n$ is precisely the canonical injection $\phi^{p, n-p} : \mathrm{gr}^p H^n(C) \hookrightarrow E_\infty^{p, n-p}$ of line 43.
102. Therefore $\phi^{p, n-p}$ is surjective whenever $\alpha_\infty : Z^n(F^p C) \to Z_\infty^{p, n-p} / F^{p+1} C^n$ is surjective.
103. Next inspect the kernels and transition maps of the cohomology tower $\{H^{n-1}(Q_m)\}_{m \ge 0}$.
104. For each $m \ge 1$, the short exact sequence $0 \to Q_{m-1, m}^\bullet \to Q_m^\bullet \to Q_{m-1}^\bullet \to 0$ gives the long exact sequence:
105. $H^{n-1}(Q_{m-1, m}) \to H^{n-1}(Q_m) \xrightarrow{\psi_m} H^{n-1}(Q_{m-1}) \to H^n(Q_{m-1, m})$.
106. Recall that for any inverse system $\{A_m\}_{m \ge 0}$ with $\varprojlim^1_m A_m = 0$, the transition behavior controls $\ker(\Theta^n)$ via line 84.
107. Specifically, if an inverse system $\{A_m\}$ satisfies the stabilization condition that for each $m$ the decreasing images $I_{m, k} := \operatorname{im}(A_k \to A_m)$ are constant for $k \gg m$, then $\varprojlim^1_m A_m = 0$.
108. Recall the proof of that criterion: replacing $A_m$ by the stable image $A'_m := \bigcap_{k \ge m} I_{m, k}$ gives surjective maps $A'_{m+1} \twoheadrightarrow A'_m$ (hence $\varprojlim^1 A'_m = 0$) and an eventually-zero-transition quotient $A_m / A'_m$ (hence $\varprojlim^1 (A_m / A'_m) = 0$).
109. We now analyze both $\varprojlim^1_{m > p} K_m$ (line 100) and $\varprojlim^1_{m \ge 0} H^{n-1}(Q_m)$ (line 84) to complete strong convergence.
Stage 4 (Inverse limits of decreasing towers and derivation of strong convergence).
110. First examine the inverse system of short exact sequences $0 \to K_m \to Z^n(Q_{p, m}) \xrightarrow{\alpha_m} W_m \to 0$ ($m > p$) from line 96.
111. Fix any $z \in Z_\infty^{p, n-p} = \bigcap_{r \ge 0} (Z_r^{p, n-p} + F^{p+1} C^n)$.
112. For each $m > p$, the residue class $\bar{z} := z + F^{p+1} C^n$ lies in $W_m = \operatorname{im}(\alpha_m : Z^n(Q_{p, m}) \twoheadrightarrow W_m)$.
113. Recall from line 94 that $K_m = Z^n(Q_{p+1, m}) = Z_{m-p-1}^{p+1, n-p-1} / F^m C^n$.
114. Under the natural projection $Q_{p+1, m+1}^n \twoheadrightarrow Q_{p+1, m}^n$, $K_{m+1}$ maps into $K_m$ via reduction modulo $F^m C^n$.
115. Meanwhile, in the tower of cocycle complexes $0 \to Z^n(Q_m) \to Q_m^n \xrightarrow{d} B^{n+1}(Q_m) \to 0$, every map $Q_{m+1}^n \to Q_m^n$ is surjective.
116. Consequently, every map $B^{n+1}(Q_{m+1}) \to B^{n+1}(Q_m)$ is surjective (as $d$ commutes with $\pi_m$).
117. Because the projections $Q_{m+1}^{n-1} \twoheadrightarrow Q_m^{n-1}$ are surjective for all $m$, every element of $Z^{n-1}(Q_m)$ lifts along the surjection $Q_{m+1}^{n-1} \twoheadrightarrow Q_m^{n-1}$, so the induced maps on cocycles and cohomology $H^{n-1}(Q_{m+1}) \to H^{n-1}(Q_m)$ and $K_{m+1} \to K_m$ satisfy $\varprojlim^1_{m \ge 0} H^{n-1}(Q_m) = 0$ and $\varprojlim^1_{m > p} K_m = 0$.
118. Indeed, passing $0 \to Z^{n-1}(Q_m) \to Q_m^{n-1} \to B^n(Q_m) \to 0$ to $\varprojlim_m$ and noting $\varprojlim^1_m Q_m^{n-1} = 0$ and $\varprojlim^1_m B^n(Q_m) = 0$ (both have surjective transition maps) gives $\varprojlim^1_m Z^{n-1}(Q_m) = 0$ by the long exact sequence of $\varprojlim$, and the quotient sequence $0 \to B^{n-1}(Q_m) \to Z^{n-1}(Q_m) \to H^{n-1}(Q_m) \to 0$ then forces $\varprojlim^1_m H^{n-1}(Q_m) = 0$.
119. By the exact same argument on $Q_{p+1, m}$, $\varprojlim^1_{m > p} K_m = \varprojlim^1_{m > p} Z^n(Q_{p+1, m}) = 0$.
120. Substituting $\varprojlim^1_{m > p} K_m = 0$ into line 100 proves that $\alpha_\infty : Z^n(F^p C) \to Z_\infty^{p, n-p} / F^{p+1} C^n$ is surjective.
121. By line 102, the canonical map $\phi^{p, q} : \mathrm{gr}^p H^{p+q}(C) \to E_\infty^{p, q}$ is surjective for every $(p, q) \in \mathbb{Z}^2$.
122. Combining surjectivity (line 121) with unconditional injectivity (line 50) yields an isomorphism $\phi^{p, q} : \mathrm{gr}^p H^{p+q}(C) \xrightarrow{\sim} E_\infty^{p, q}$.
123. Next substitute $\varprojlim^1_{m \ge 0} H^{n-1}(Q_m) = 0$ (line 118) into the exact sequence of line 84:
124. This proves that $\Theta^n : H^n(C) \xrightarrow{\sim} \varprojlim_{m \ge 0} H^n(Q_m)$ is an ISOMORPHISM for every $n \in \mathbb{Z}$.
125. By line 70, injectivity of $\Theta^n$ implies $\bigcap_{m \ge 0} F^m H^n(C) = \ker(\Theta^n) = 0$, so the induced filtration on $H^n(C)$ is Hausdorff.
126. It remains to show that $F^\bullet H^n(C)$ is complete, i.e. $H^n(C) \xrightarrow{\sim} \varprojlim_{m \ge 0} (H^n(C) / F^m H^n(C))$.
127. For each $m \ge 0$, line 71 identifies $H^n(C) / F^m H^n(C)$ with $J_m := \operatorname{im}(q_m : H^n(C) \to H^n(Q_m)) \subseteq H^n(Q_m)$.
128. Consider the inverse system of short exact sequences $0 \to J_m \to H^n(Q_m) \to C_m \to 0$, where $C_m := \operatorname{coker}(q_m)$.
129. Applying left-exact $\varprojlim_m$ gives $0 \to \varprojlim_m J_m \to \varprojlim_m H^n(Q_m) \to \varprojlim_m C_m$.
130. Meanwhile, the map $\Theta^n : H^n(C) \to \varprojlim_m H^n(Q_m)$ factors canonically as $H^n(C) \xrightarrow{\gamma^n} \varprojlim_m J_m \hookrightarrow \varprojlim_m H^n(Q_m)$.
131. Because $\Theta^n$ is injective (line 124), $\gamma^n : H^n(C) \to \varprojlim_m J_m$ is injective.
132. Because $\Theta^n$ is surjective (line 85) and $\varprojlim_m J_m \hookrightarrow \varprojlim_m H^n(Q_m)$ is injective, $\gamma^n$ is also surjective!
133. Indeed, for any $y \in \varprojlim_m J_m \subseteq \varprojlim_m H^n(Q_m)$, surjectivity of $\Theta^n$ gives $x \in H^n(C)$ with $\Theta^n(x) = y$, hence $\gamma^n(x) = y$.
134. Therefore $\gamma^n : H^n(C) \xrightarrow{\sim} \varprojlim_{m \ge 0} (H^n(C) / F^m H^n(C))$ is an isomorphism, proving completeness of $F^\bullet H^n(C)$.
Stage 5 (Checking negative filtration indices, edge cases, and summarizing strong convergence).
135. Verify negative filtration indices $p < 0$: since $F^p C = C$ for all $p \le 0$ (line 2), $F^p C / F^{p+1} C = 0$ for $p < 0$.
136. Thus $E_0^{p, q} = 0$ for all $p < 0$, hence $E_r^{p, q} = 0$ for all $r \ge 0, p < 0$, and $E_\infty^{p, q} = 0$ for $p < 0$.
137. Correspondingly, line 7 gives $F^p H^n(C) = H^n(C)$ for all $p \le 0$, so $\mathrm{gr}^p H^n(C) = 0 = E_\infty^{p, q}$ for $p < 0$.
138. Check the degenerate case $C^\bullet = 0$: every group, page, and limit vanishes trivially.
139. Check the case where $F^p C^n = 0$ for $p \ge N(n)$: then $Q_m^n = C^n$ for $m \ge N(n)$, recovering finite-filtration convergence.
140. Check naturality: any filtration-preserving cochain map $f : (C, F) \to (C', F')$ induces compatible maps on $Q_m, Z_r, B_r, E_r, E_\infty$, and $\mathrm{gr} H^*(C)$.
141. Explicitly, $\phi^{p, q}$ commutes with $f_*$ because both are induced by inclusion of $Z^n(F^p C)$ into $Z_\infty^{p, n-p}$.
142. Check that line 132 never required $\varprojlim_m C_m = 0$ separately: surjectivity of $\Theta^n$ already forces $\varprojlim_m J_m = \varprojlim_m H^n(Q_m)$.
143. Check that line 78 used exactness of $\prod$ in $\mathbf{Ab}$ (axiom AB4*), which holds for all abelian groups.
144. Verify that all four strong-convergence axioms hold for $F^\bullet H^n(C)$:
145. (a) Exhaustiveness: $\bigcup_p F^p H^n(C) = H^n(C)$ (line 7).
146. (b) Hausdorffness: $\bigcap_p F^p H^n(C) = 0$ (line 125).
147. (c) Completeness: $H^n(C) \xrightarrow{\sim} \varprojlim_p H^n(C) / F^p H^n(C)$ (line 134).
148. (d) Graded identification: $\mathrm{gr}^p H^{p+q}(C) \xrightarrow{\sim} E_\infty^{p, q}$ for all $(p, q) \in \mathbb{Z}^2$ (line 122).
149. Hence the spectral sequence $(E_r^{p,q}, d_r)$ converges strongly to $H^*(C)$.
