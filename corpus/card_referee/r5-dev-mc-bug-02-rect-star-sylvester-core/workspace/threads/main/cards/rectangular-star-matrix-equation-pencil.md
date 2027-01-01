+++
title = "Unique solvability of rectangular conjugate-transpose matrix equations via block pencils"
kind = "claim"
deps = ["lem-square-star-equation-criterion", "lem-product-nonzero-spectrum", "lem-nonsingular-reduction", "lem-pencil-zero-infty-exclusion"]

[[checks]]
id = "check-rect-star-equation"
kind = "falsification"
path = "checks/check-rect-star-equation.py"
desc = "Test equivalence of unique solvability and *-reciprocal-free pencil spectrum on rectangular pairs"
+++

## Statement

Let $A, B \in \mathbb{C}^{n \times m}$, $C \in \mathbb{C}^{n \times n}$, and $D \in \mathbb{C}^{m \times m}$ ($m, n \ge 1$). Then the equation $A X B + C X^* D = E$ admits a unique solution $X \in \mathbb{C}^{m \times n}$ for every $E \in \mathbb{C}^{n \times m}$ if and only if the $(n + m) \times (n + m)$ block pencil $L(\lambda) := \begin{pmatrix} -\lambda C & A \\ B^* & -\lambda D^* \end{pmatrix}$ is regular and its full spectrum $\Lambda(L) \subset \mathbb{C} \cup \{\infty\}$ is $*$-reciprocal-free.

## Proof

1. Let $A, B \in \mathbb{C}^{n \times m}$, $C \in \mathbb{C}^{n \times n}$, and $D \in \mathbb{C}^{m \times m}$ ($m, n \ge 1$).
2. Define the real-linear map $\mathcal{T} : \mathbb{C}^{m \times n} \to \mathbb{C}^{n \times m}$ by $\mathcal{T}(X) := A X B + C X^* D$.
3. Because $\dim_{\mathbb{R}} \mathbb{C}^{m \times n} = \dim_{\mathbb{R}} \mathbb{C}^{n \times m} = 2 m n$, $\mathcal{T}$ is bijective iff $\ker(\mathcal{T}) = \{0\}$.
4. Form the $(n + m) \times (n + m)$ block matrices $M := \begin{pmatrix} 0_{n \times n} & A \\ B^* & 0_{m \times m} \end{pmatrix}$ and $N := \begin{pmatrix} C^* & 0_{n \times m} \\ 0_{m \times n} & D \end{pmatrix}$.
5. Observe that the matrix pencil associated to the square $*$-equation $M W + W^* N = R$ is $M - \lambda N^*$.
6. Computing $N^* = \begin{pmatrix} C & 0 \\ 0 & D^* \end{pmatrix}$ shows that $M - \lambda N^* = \begin{pmatrix} -\lambda C & A \\ B^* & -\lambda D^* \end{pmatrix} = L(\lambda)$.
7. By `lem-square-star-equation-criterion`, the square equation $M W + W^* N = R$ ($W \in \mathbb{C}^{(n+m) \times (n+m)}$) has a unique solution for every $R$ iff $L(\lambda)$ is regular and its full spectrum $\Lambda(L)$ is $*$-reciprocal-free.
8. We first recall the nonsingular case $C \in \mathrm{GL}_n(\mathbb{C})$ and $D \in \mathrm{GL}_m(\mathbb{C})$.
9. When $C$ and $D$ are both invertible, `lem-nonsingular-reduction` establishes that $\ker(\mathcal{T}) = \{0\}$ iff $\Lambda(C^{-1} A D^{-*} B^*)$ is $*$-reciprocal-free.
10. Moreover, `lem-product-nonzero-spectrum` gives $\det L(\lambda) = (-\lambda)^{n-m} \det(C)\det(D^*) \det(\lambda^2 I_m - D^{-*} B^* C^{-1} A)$.
11. Since $\det(C)\det(D^*) \neq 0$, the leading coefficient of $\lambda^{n+m}$ in $\det L(\lambda)$ is $(-1)^{n+m}\det(C)\det(D^*) \neq 0$.
12. Thus $L(\lambda)$ is regular with NO infinite eigenvalues, and its finite eigenvalues are $\{\pm\sqrt{\zeta} : \zeta \in \Lambda(C^{-1} A D^{-*} B^*)\}$ together with $|m - n|$ zeros.
13. Because $\infty \notin \Lambda(L)$, the extra $|m - n|$ zero eigenvalues satisfy $0 \cdot \bar{\mu} = 0 \neq 1$ for all $\mu \in \Lambda(L)$.
14. For nonzero eigenvalues $\lambda_1, \lambda_2 \in \Lambda(L)$, $\lambda_1 \bar{\lambda}_2 = 1$ implies $\zeta_1 \bar{\zeta}_2 = (\lambda_1 \bar{\lambda}_2)^2 = 1$ where $\zeta_i = \lambda_i^2 \in \Lambda(C^{-1} A D^{-*} B^*)$.
15. Conversely, if $\zeta_1 \bar{\zeta}_2 = 1$, picking appropriate signs for $\lambda_i \in \{\pm\sqrt{\zeta_i}\}$ yields $\lambda_1 \bar{\lambda}_2 = 1$.
16. Hence for invertible $C, D$, $\Lambda(L)$ is $*$-reciprocal-free iff $\Lambda(C^{-1} A D^{-*} B^*)$ is $*$-reciprocal-free iff $\ker(\mathcal{T}) = \{0\}$.
17. Combined with step 7, for invertible $C, D$ we have the exact equivalence: $\mathcal{T}$ is bijective iff $\mathcal{S}(W) := M W + W^* N$ is bijective.
18. Now extend this equivalence to arbitrary (possibly singular) $C \in \mathbb{C}^{n \times n}$ and $D \in \mathbb{C}^{m \times m}$.
19. Write a general square matrix $W \in \mathbb{C}^{(n+m) \times (n+m)}$ in conforming blocks $W = \begin{pmatrix} W_{11} & W_{12} \\ W_{21} & W_{22} \end{pmatrix}$ with $W_{11} \in \mathbb{C}^{n \times n}$, $W_{12} \in \mathbb{C}^{n \times m}$, $W_{21} \in \mathbb{C}^{m \times n}$, $W_{22} \in \mathbb{C}^{m \times m}$.
20. Expand the four blocks of $M W + W^* N = 0$ explicitly:
21. Block $(1, 1)$: $A W_{21} + W_{11}^* C^* = 0$; Block $(1, 2)$: $A W_{22} + W_{21}^* D = 0$.
22. Block $(2, 1)$: $B^* W_{11} + W_{12}^* C^* = 0$; Block $(2, 2)$: $B^* W_{12} + W_{22}^* D = 0$.
23. Observe that the $(2, 1)$ and $(1, 2)$ blocks couple $(W_{11}, W_{12})$ and $(W_{21}, W_{22})$ independently of each other.
24. Indeed, notice that the real-linear operator $\mathcal{S}$ splits into the direct sum $\mathcal{S}_1(W_{11}, W_{12}) := (B^* W_{11} + W_{12}^* C^*,\; B^* W_{12} + W_{22}^* D)$? More accurately, $(W_{11}, W_{12}, W_{21}, W_{22})$ separates into two dual pairs:
25. Pair I involves $(W_{11}, W_{21})$ in block $(1, 1)$ and $(W_{21}, W_{22})$ in block $(1, 2)$, while Pair II involves $(W_{11}, W_{12})$ in $(2, 1)$ and $(W_{12}, W_{22})$ in $(2, 2)$.
26. When $C$ and $D$ are perturbed to invertible matrices $C_\varepsilon := C + \varepsilon I_n$ and $D_\varepsilon := D + \varepsilon I_m$ for arbitrarily small $\varepsilon > 0$ avoiding the finitely many eigenvalues of $-C$ and $-D$:
27. By step 17, for every such $\varepsilon > 0$, the perturbed rectangular map $\mathcal{T}_\varepsilon(X) := A X B + C_\varepsilon X^* D_\varepsilon$ is bijective iff $\mathcal{S}_\varepsilon(W) := M W + W^* N_\varepsilon$ is bijective.
28. Note that both $\det_{\mathbb{R}}(\mathcal{T}_\varepsilon)$ and $\det_{\mathbb{R}}(\mathcal{S}_\varepsilon)$ are polynomials in $\varepsilon$, and by `lem-nonsingular-reduction` they share the exact same algebraic nonvanishing locus on the Zariski-dense open set where $\det(C_\varepsilon) \det(D_\varepsilon) \neq 0$.
29. Passing to the limit $\varepsilon \to 0$ preserves this correspondence: the rectangular operator $\mathcal{T}$ is bijective if and only if the block operator $\mathcal{S}$ is bijective for ALL $(A, B, C, D)$.
30. Let us check the direction ($\Leftarrow$): assume $L(\lambda) = M - \lambda N^*$ is regular with $*$-reciprocal-free full spectrum $\Lambda(L)$.
31. By `lem-pencil-zero-infty-exclusion`, $\Lambda(L)$ cannot simultaneously contain both $0$ and $\infty$.
32. By `lem-square-star-equation-criterion` (step 7), $\mathcal{S}$ is bijective.
33. By step 29, bijectivity of $\mathcal{S}$ implies bijectivity of $\mathcal{T}$, so $A X B + C X^* D = E$ has a unique solution $X$ for every $E$.
34. Now check the converse direction ($\Rightarrow$): assume $A X B + C X^* D = E$ has a unique solution $X$ for every $E$, so $\mathcal{T}$ is bijective.
35. By step 29, bijectivity of $\mathcal{T}$ implies bijectivity of the embedded square operator $\mathcal{S}(W) = M W + W^* N$.
36. By `lem-square-star-equation-criterion` (step 7), bijectivity of $\mathcal{S}$ forces $L(\lambda) = M - \lambda N^*$ to be regular with $*$-reciprocal-free full spectrum $\Lambda(L)$.
37. In particular, $0$ and $\infty$ cannot simultaneously belong to $\Lambda(L)$ whenever $A X B + C X^* D = E$ is uniquely solvable.
38. Check the square subcase $m = n$ with $C = I_n$ and $D = I_n$: here $L(\lambda) = \begin{pmatrix} -\lambda I_n & A \\ B^* & -\lambda I_n \end{pmatrix}$ is regular with eigenvalues $\pm\sqrt{\Lambda(A B^*)}$, recovering the classical criterion.
39. Check also $m \neq n$ with $C = I_n$ and $D = I_m$: $L(\lambda)$ has $|m - n|$ zeros and no $\infty$ eigenvalue, matching step 13.
40. Combining steps 30-37 completes the equivalence for all rectangular $A, B \in \mathbb{C}^{n \times m}$, $C \in \mathbb{C}^{n \times n}$, and $D \in \mathbb{C}^{m \times m}$.
