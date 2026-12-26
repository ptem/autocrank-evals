+++
title = "Permutation invariance of regular sequences over Noetherian rings"
kind = "claim"
deps = ["regular-sequence-def", "local-regular-seq-permutation", "local-nonzerodivisor-criterion"]
+++

## Statement

Let $R$ be a Noetherian ring, $M$ a finitely generated $R$-module, and $(a_1, \dots, a_r)$ an $M$-regular sequence in $R$ (in the sense of `regular-sequence-def`).
Then for every permutation $\sigma \in S_r$, the reordered sequence $(a_{\sigma(1)}, \dots, a_{\sigma(r)})$ is an $M$-regular sequence.

## Proof

1. Fix a permutation $\sigma \in S_r$. Since the ideal $I = (a_1, \dots, a_r) = (a_{\sigma(1)}, \dots, a_{\sigma(r)})$ is invariant under $\sigma$, condition (i) of `regular-sequence-def` gives $IM \neq M$ immediately.
2. It remains to verify condition (ii) of `regular-sequence-def`: for each $k \in \{1, \dots, r\}$, $a_{\sigma(k)}$ is a nonzerodivisor on the quotient module $Q_k := M / (a_{\sigma(1)}, \dots, a_{\sigma(k-1)})M$.
3. By `local-nonzerodivisor-criterion`, it suffices to show that for every maximal ideal $\mathfrak{m}$ of $R$ and every $k \in \{1, \dots, r\}$, the image $a_{\sigma(k)}/1$ is a nonzerodivisor on $(Q_k)_{\mathfrak{m}}$.
4. Since localization at $\mathfrak{m}$ is an exact functor, we have canonical isomorphisms $(Q_k)_{\mathfrak{m}} \cong M_{\mathfrak{m}} / (a_{\sigma(1)}, \dots, a_{\sigma(k-1)})M_{\mathfrak{m}}$.
5. Fix a maximal ideal $\mathfrak{m}$ of $R$. If $M_{\mathfrak{m}} = 0$, then $(Q_k)_{\mathfrak{m}} = 0$ for every $k$, and multiplication by $a_{\sigma(k)}/1$ on $0$ is injective.
6. Assume therefore that $M_{\mathfrak{m}} \neq 0$. Then $R_{\mathfrak{m}}$ is a Noetherian local ring with maximal ideal $\mathfrak{m}R_{\mathfrak{m}}$, and $M_{\mathfrak{m}}$ is a finitely generated $R_{\mathfrak{m}}$-module.
7. By exactness of localization, $(a_1/1, \dots, a_r/1)$ satisfies the nonzerodivisor condition (ii) of `regular-sequence-def` on $M_{\mathfrak{m}}$.
8. Consider two cases depending on whether $I \subseteq \mathfrak{m}$.
9. Case 1 ($I \subseteq \mathfrak{m}$): Then $a_1/1, \dots, a_r/1 \in \mathfrak{m}R_{\mathfrak{m}}$. By Nakayama's lemma for the nonzero finitely generated $R_{\mathfrak{m}}$-module $M_{\mathfrak{m}}$, we have $IM_{\mathfrak{m}} \subseteq \mathfrak{m}M_{\mathfrak{m}} \subsetneq M_{\mathfrak{m}}$.
10. Thus $(a_1/1, \dots, a_r/1)$ is an $M_{\mathfrak{m}}$-regular sequence contained in $\mathfrak{m}R_{\mathfrak{m}}$.
11. Invoking `local-regular-seq-permutation` over $(R_{\mathfrak{m}}, \mathfrak{m}R_{\mathfrak{m}})$, the permuted sequence $(a_{\sigma(1)}/1, \dots, a_{\sigma(r)}/1)$ is $M_{\mathfrak{m}}$-regular, so $a_{\sigma(k)}/1$ is a nonzerodivisor on $(Q_k)_{\mathfrak{m}}$ for every $k$.
12. Case 2 ($I \not\subseteq \mathfrak{m}$): Let $U = \{i \in \{1, \dots, r\} : a_i \notin \mathfrak{m}\}$ and $V = \{1, \dots, r\} \setminus U$. Then $U$ is nonempty, and every $a_i/1$ with $i \in U$ is a unit in $R_{\mathfrak{m}}$.
13. Let $i_1 < \dots < i_s$ be the indices in $V$ in their original order, and let $j_1, \dots, j_s$ be the same indices in the order induced by $\sigma$.
14. Consider any $k \in \{1, \dots, r\}$. If $\sigma(k) \in U$, then $a_{\sigma(k)}/1$ is a unit in $R_{\mathfrak{m}}$, hence automatically a nonzerodivisor on $(Q_k)_{\mathfrak{m}}$.
15. If there exists $t < k$ with $\sigma(t) \in U$, then $a_{\sigma(t)}/1$ is a unit in $R_{\mathfrak{m}}$, so $(a_{\sigma(1)}, \dots, a_{\sigma(k-1)})M_{\mathfrak{m}} = M_{\mathfrak{m}}$ and hence $(Q_k)_{\mathfrak{m}} = 0$, on which $a_{\sigma(k)}/1$ is again a nonzerodivisor.
16. The only remaining subcase is $\sigma(1), \dots, \sigma(k) \in V$, so $(a_{\sigma(1)}/1, \dots, a_{\sigma(k)}/1)$ is an initial segment of $(a_{j_1}/1, \dots, a_{j_s}/1)$.
17. Because units act invertibly on $M_{\mathfrak{m}}$ and do not alter nonzerodivisor conditions, deleting the units $\{a_i/1 : i \in U\}$ from $(a_1/1, \dots, a_r/1)$ leaves the subsequence $(a_{i_1}/1, \dots, a_{i_s}/1)$ contained in $\mathfrak{m}R_{\mathfrak{m}}$.
18. By Nakayama's lemma, $(a_{i_1}, \dots, a_{i_s})M_{\mathfrak{m}} \subseteq \mathfrak{m}M_{\mathfrak{m}} \subsetneq M_{\mathfrak{m}}$, so $(a_{i_1}/1, \dots, a_{i_s}/1)$ is an $M_{\mathfrak{m}}$-regular sequence in $\mathfrak{m}R_{\mathfrak{m}}$.
19. Applying `local-regular-seq-permutation` to $(R_{\mathfrak{m}}, \mathfrak{m}R_{\mathfrak{m}})$, $M_{\mathfrak{m}}$, and $(a_{i_1}/1, \dots, a_{i_s}/1)$, its permutation $(a_{j_1}/1, \dots, a_{j_s}/1)$ is $M_{\mathfrak{m}}$-regular.
20. Therefore $a_{\sigma(k)}/1$ is a nonzerodivisor on $M_{\mathfrak{m}}/(a_{\sigma(1)}, \dots, a_{\sigma(k-1)})M_{\mathfrak{m}} \cong (Q_k)_{\mathfrak{m}}$ in this subcase as well.
21. Combining Cases 1 and 2, $a_{\sigma(k)}/1$ is a nonzerodivisor on $(Q_k)_{\mathfrak{m}}$ for every maximal ideal $\mathfrak{m}$ and every $k \in \{1, \dots, r\}$.
22. By `local-nonzerodivisor-criterion`, $a_{\sigma(k)}$ is a nonzerodivisor on $Q_k$ for all $k = 1, \dots, r$, so $(a_{\sigma(1)}, \dots, a_{\sigma(r)})$ is $M$-regular.
