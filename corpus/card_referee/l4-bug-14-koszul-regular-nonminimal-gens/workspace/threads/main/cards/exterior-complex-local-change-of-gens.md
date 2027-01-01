+++
title = "Exterior-acyclicity invariance under generator transitions invertible modulo the ideal"
kind = "lemma"
deps = ["exterior-acyclic-sequence-def"]
+++

## Statement

Let $R$ be a commutative ring with $1$, and let $f = (f_1, \dots, f_r)$ and $g = (g_1, \dots, g_r)$ be two sequences of the **same length $r$** generating the same ideal $I = (f_1, \dots, f_r) = (g_1, \dots, g_r)$. Suppose there exists a square matrix $C = (c_{ij}) \in M_r(R)$ such that $g_j = \sum_{i=1}^r c_{ij} f_i$ for all $1 \le j \le r$ and $\det(C)$ maps to a unit in $R/I$. If $f_1, \dots, f_r$ is exterior-acyclic, then $g_1, \dots, g_r$ is exterior-acyclic.

## Proof

1. Because localization at any prime ideal $\mathfrak{p} \in \operatorname{Spec}(R)$ is an exact functor and a module $N$ vanishes if and only if $N_\mathfrak{p} = 0$ for all $\mathfrak{p} \in \operatorname{Spec}(R)$, it suffices to show $H_i(K_\bullet(R; g))_\mathfrak{p} \cong H_i(K_\bullet(R_\mathfrak{p}; g/1)) = 0$ for every $i > 0$ and every prime $\mathfrak{p} \in \operatorname{Spec}(R)$.
2. Fix a prime ideal $\mathfrak{p} \in \operatorname{Spec}(R)$ and distinguish two cases according to whether $I \subseteq \mathfrak{p}$.
3. Case 1: $I \not\subseteq \mathfrak{p}$. Then $I R_\mathfrak{p} = R_\mathfrak{p}$, so we can choose elements $a_1, \dots, a_r \in R_\mathfrak{p}$ with $\sum_{j=1}^r a_j (g_j/1) = 1$ in $R_\mathfrak{p}$.
4. Set $\eta := \sum_{j=1}^r a_j e_j \in K_1(R_\mathfrak{p}; g/1)$, and define $R_\mathfrak{p}$-linear homotopy maps $h_p : K_p(R_\mathfrak{p}; g/1) \to K_{p+1}(R_\mathfrak{p}; g/1)$ by $h_p(\omega) := \eta \wedge \omega$.
5. Using the graded derivation rule for $d$ on the exterior algebra and $d_1(\eta) = \sum_{j=1}^r a_j (g_j/1) = 1$, every $\omega \in K_p(R_\mathfrak{p}; g/1)$ satisfies $d_{p+1}(h_p(\omega)) + h_{p-1}(d_p(\omega)) = d_1(\eta) \wedge \omega - \eta \wedge d_p(\omega) + \eta \wedge d_p(\omega) = \omega$.
6. Thus $K_\bullet(R_\mathfrak{p}; g/1)$ is contractible, so $H_i(K_\bullet(R_\mathfrak{p}; g/1)) = 0$ for all $i \ge 0$, and in particular for all $i > 0$.
7. Case 2: $I \subseteq \mathfrak{p}$. By hypothesis $\det(C) \pmod I$ is a unit in $R/I$, so there exist $w \in R$ and $y \in I$ with $w \det(C) = 1 + y$.
8. Because $y \in I \subseteq \mathfrak{p}$ while $1 \notin \mathfrak{p}$, we have $1 + y \notin \mathfrak{p}$ and therefore $\det(C) \notin \mathfrak{p}$.
9. Hence $\det(C)/1$ is a unit in $R_\mathfrak{p}$, so the localized matrix $C/1 \in M_r(R_\mathfrak{p})$ lies in $\operatorname{GL}_r(R_\mathfrak{p})$.
10. Define the $R_\mathfrak{p}$-linear isomorphism $\psi_1 : R_\mathfrak{p}^r \xrightarrow{\sim} R_\mathfrak{p}^r$ by $\psi_1(e'_j) := \sum_{i=1}^r (c_{ij}/1) e_i$, and extend it multiplicatively to an isomorphism of exterior algebras $\psi_\bullet = \bigwedge^\bullet \psi_1 : K_\bullet(R_\mathfrak{p}; g/1) \xrightarrow{\sim} K_\bullet(R_\mathfrak{p}; f/1)$.
11. For every basis element $e'_j \in K_1(R_\mathfrak{p}; g/1)$, we have $d^f_1(\psi_1(e'_j)) = \sum_{i=1}^r (c_{ij}/1)(f_i/1) = g_j/1 = d^g_1(e'_j) = \psi_0(d^g_1(e'_j))$, and by induction on degree using the graded derivation property of $d^f$ and $d^g$, $\psi_\bullet$ commutes with the differentials in every degree.
12. Therefore $\psi_\bullet$ is an isomorphism of chain complexes, inducing isomorphisms $H_i(K_\bullet(R_\mathfrak{p}; g/1)) \cong H_i(K_\bullet(R_\mathfrak{p}; f/1)) \cong H_i(K_\bullet(R; f))_\mathfrak{p} = 0$ for every $i > 0$.
13. Combining Cases 1 and 2, $H_i(K_\bullet(R; g))_\mathfrak{p} = 0$ for all primes $\mathfrak{p} \in \operatorname{Spec}(R)$, hence $H_i(K_\bullet(R; g)) = 0$ for all $i > 0$.
