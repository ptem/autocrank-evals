+++
title = "Exterior-acyclicity invariance under generator transitions invertible modulo the ideal"
kind = "claim"
deps = ["exterior-acyclic-sequence-def"]
+++

## Statement

Let $S$ be a commutative ring with $1$, and let $k = (k_1, \dots, k_n)$ and $m = (m_1, \dots, m_n)$ be two sequences of the **same length $n$** generating the same ideal $J = (k_1, \dots, k_n) = (m_1, \dots, m_n)$. Suppose there exists a square matrix $T = (c_{ij}) \in M_n(S)$ such that $m_j = \sum_{i=1}^n c_{ij} k_i$ for all $1 \le j \le n$ and $\det(T)$ maps to a unit in $S/J$. If $k_1, \dots, k_n$ is exterior-acyclic, then $m_1, \dots, m_n$ is exterior-acyclic.

## Proof

1. Because localization at any prime ideal $\mathfrak{p} \in \operatorname{Spec}(S)$ is an exact functor and a module $N$ vanishes if and only if $N_\mathfrak{p} = 0$ for all $\mathfrak{p} \in \operatorname{Spec}(S)$, it suffices to show $H_i(L_\bullet(S; m))_\mathfrak{p} \cong H_i(L_\bullet(S_\mathfrak{p}; m/1)) = 0$ for every $i > 0$ and every prime $\mathfrak{p} \in \operatorname{Spec}(S)$.
2. Fix a prime ideal $\mathfrak{p} \in \operatorname{Spec}(S)$ and distinguish two cases according to whether $J \subseteq \mathfrak{p}$.
3. Case 1: $J \not\subseteq \mathfrak{p}$. Then $J S_\mathfrak{p} = S_\mathfrak{p}$, so we can choose elements $a_1, \dots, a_n \in S_\mathfrak{p}$ with $\sum_{j=1}^n a_j (m_j/1) = 1$ in $S_\mathfrak{p}$.
4. Set $\xi := \sum_{j=1}^n a_j e_j \in L_1(S_\mathfrak{p}; m/1)$, and define $S_\mathfrak{p}$-linear homotopy maps $h_p : L_p(S_\mathfrak{p}; m/1) \to L_{p+1}(S_\mathfrak{p}; m/1)$ by $h_p(\tau) := \xi \wedge \tau$.
5. Using the graded derivation rule for $d$ on the exterior algebra and $d_1(\xi) = \sum_{j=1}^n a_j (m_j/1) = 1$, every $\tau \in L_p(S_\mathfrak{p}; m/1)$ satisfies $d_{p+1}(h_p(\tau)) + h_{p-1}(d_p(\tau)) = d_1(\xi) \wedge \tau - \xi \wedge d_p(\tau) + \xi \wedge d_p(\tau) = \tau$.
6. Thus $L_\bullet(S_\mathfrak{p}; m/1)$ is contractible, so $H_i(L_\bullet(S_\mathfrak{p}; m/1)) = 0$ for all $i \ge 0$, and in particular for all $i > 0$.
7. Case 2: $J \subseteq \mathfrak{p}$. By hypothesis $\det(T) \pmod J$ is a unit in $S/J$, so there exist $w \in S$ and $y \in J$ with $w \det(T) = 1 + y$.
8. Because $y \in J \subseteq \mathfrak{p}$ while $1 \notin \mathfrak{p}$, we have $1 + y \notin \mathfrak{p}$ and therefore $\det(T) \notin \mathfrak{p}$.
9. Hence $\det(T)/1$ is a unit in $S_\mathfrak{p}$, so the localized matrix $T/1 \in M_n(S_\mathfrak{p})$ lies in $\operatorname{GL}_n(S_\mathfrak{p})$.
10. Define the $S_\mathfrak{p}$-linear isomorphism $\sigma_1 : S_\mathfrak{p}^n \xrightarrow{\sim} S_\mathfrak{p}^n$ by $\sigma_1(e'_j) := \sum_{i=1}^n (c_{ij}/1) e_i$, and extend it multiplicatively to an isomorphism of exterior algebras $\sigma_\bullet = \bigwedge^\bullet \sigma_1 : L_\bullet(S_\mathfrak{p}; m/1) \xrightarrow{\sim} L_\bullet(S_\mathfrak{p}; k/1)$.
11. For every basis element $e'_j \in L_1(S_\mathfrak{p}; m/1)$, we have $d^k_1(\sigma_1(e'_j)) = \sum_{i=1}^n (c_{ij}/1)(k_i/1) = m_j/1 = d^m_1(e'_j) = \sigma_0(d^m_1(e'_j))$, and by induction on degree using the graded derivation property of $d^k$ and $d^m$, $\sigma_\bullet$ commutes with the differentials in every degree.
12. Therefore $\sigma_\bullet$ is an isomorphism of chain complexes, inducing isomorphisms $H_i(L_\bullet(S_\mathfrak{p}; m/1)) \cong H_i(L_\bullet(S_\mathfrak{p}; k/1)) \cong H_i(L_\bullet(S; k))_\mathfrak{p} = 0$ for every $i > 0$.
13. Combining Cases 1 and 2, $H_i(L_\bullet(S; m))_\mathfrak{p} = 0$ for all primes $\mathfrak{p} \in \operatorname{Spec}(S)$, hence $H_i(L_\bullet(S; m)) = 0$ for all $i > 0$.
