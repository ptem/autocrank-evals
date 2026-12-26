+++
title = "Cosetwise obstruction criterion for inverse-closed left transversals in finite groups"
kind = "claim"
+++

## Statement

Let $G$ be a finite group and $H$ a subgroup of $G$. Say that $H$ admits an inverse-closed left transversal if there exists a subset $T \subseteq G$ such that $1 \in T$, $T = T^{-1}$, and $G = \bigsqcup_{t \in T} tH$ (that is, $T$ contains exactly one representative from each left coset of $H$ in $G$).
Then $H$ fails to admit an inverse-closed left transversal in $G$ if and only if there exists $g \in G \setminus H$ such that the left coset $gH$ contains no involution (no element of order $2$) and satisfies $xH = x^{-1}H$ for every $x \in gH$.

## Proof

1. First prove the 'if' direction. Suppose there exists $g \in G \setminus H$ such that $gH$ contains no involution and $xH = x^{-1}H$ for all $x \in gH$.
2. Assume for contradiction that $G$ has an inverse-closed left transversal $T$ of $H$ with $1 \in T$.
3. Since $T$ is a left transversal, there is a unique element $t \in T \cap gH$.
4. Because $T = T^{-1}$, we also have $t^{-1} \in T$.
5. By hypothesis on $gH$, since $t \in gH$ we have $t^{-1}H = tH = gH$, so $t^{-1} \in T \cap gH$.
6. Uniqueness of the representative of $gH$ in $T$ forces $t = t^{-1}$, i.e., $t^2 = 1$.
7. Since $g \notin H$ we have $t \neq 1$, so $t$ is an involution in $gH$, contradicting our assumption.
8. Thus $H$ admits no inverse-closed left transversal.
9. Now prove the 'only if' direction by contraposition.
10. Assume that for every left coset $gH \neq H$, either $gH$ contains an involution or there exists an element $x \in gH$ such that $x^{-1}H \neq xH$.
11. We construct an inverse-closed left transversal $T$ of $H$ in $G$ by choosing a maximal partial transversal.
12. Begin by setting $T_0 = \{1\}$, which represents the trivial coset $H$ and satisfies $T_0 = T_0^{-1}$.
13. For every left coset $gH \neq H$ that contains an involution $u \in gH$, choose one such involution $u$ and add it to $T_0$.
14. Let $T_1$ be the resulting subset; since each added element satisfies $u^{-1} = u$ and comes from a distinct left coset, $T_1 = T_1^{-1}$ and the left cosets $\{tH : t \in T_1\}$ are pairwise disjoint.
15. Let $\mathcal{R}$ be the set of remaining left cosets of $H$ not represented in $T_1$.
16. If $\mathcal{R} = \emptyset$, set $T = T_1$ and we are done.
17. Otherwise, let $T$ be a subset of $G$ of maximum cardinality satisfying: (a) $T_1 \subseteq T$, (b) $T = T^{-1}$, and (c) the left cosets $\{tH : t \in T\}$ are pairwise distinct.
18. Suppose for contradiction that some left coset $zH$ is not represented by any element of $T$.
19. Since $zH \notin \{tH : t \in T_1\}$, the coset $zH$ is neither $H$ nor does it contain any involution.
20. By our standing hypothesis on $zH$, there exists an element $x \in zH$ such that $x^{-1}H \neq xH$.
21. Observe that $x^{-1}H \neq H$, since $x^{-1} \in H$ would imply $x \in H$ and $zH = H$.
22. Moreover, $x \neq x^{-1}$, because $x = x^{-1}$ would make $x$ an involution in $zH$, contradicting step 19.
23. Since $xH = zH$ is not represented in $T$ and $x^{-1}H \neq xH$, neither $x$ nor $x^{-1}$ lies in $T$, and the two cosets $xH$ and $x^{-1}H$ are distinct.
24. Consider the enlarged set $T' = T \cup \{x, x^{-1}\}$.
25. By construction $T_1 \subseteq T'$, $(T')^{-1} = T'$, and $|T'| = |T| + 2 > |T|$.
26. Because $xH \neq x^{-1}H$ and $xH$ is disjoint from $\bigcup_{t \in T} tH$, the cosets $\{tH : t \in T'\}$ remain pairwise distinct.
27. This contradicts the maximality of $|T|$.
28. Therefore every left coset of $H$ is represented in $T$, so $T$ is an inverse-closed left transversal of $H$ in $G$.
