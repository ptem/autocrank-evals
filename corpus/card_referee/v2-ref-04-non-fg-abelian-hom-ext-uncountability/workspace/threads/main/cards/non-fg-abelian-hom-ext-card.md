+++
title = "Uncountability of Hom(A, Z) or Ext(A, Z) for non-finitely-generated abelian groups"
kind = "claim"
+++

## Statement

Let $A$ be an abelian group that is not finitely generated.
Then at least one of the abelian groups $\operatorname{Hom}_{\mathbb{Z}}(A, \mathbb{Z})$ or $\operatorname{Ext}^1_{\mathbb{Z}}(A, \mathbb{Z})$ is uncountable.

## Proof

1. Write $\operatorname{Hom}(-, \mathbb{Z}) = \operatorname{Hom}_{\mathbb{Z}}(-, \mathbb{Z})$ and $\operatorname{Ext}(-, \mathbb{Z}) = \operatorname{Ext}^1_{\mathbb{Z}}(-, \mathbb{Z})$.
2. Any short exact sequence $0 \to B \to A \to C \to 0$ of abelian groups induces an exact sequence $0 \to \operatorname{Hom}(C, \mathbb{Z}) \to \operatorname{Hom}(A, \mathbb{Z}) \to \operatorname{Hom}(B, \mathbb{Z}) \to \operatorname{Ext}(C, \mathbb{Z}) \to \operatorname{Ext}(A, \mathbb{Z}) \to \operatorname{Ext}(B, \mathbb{Z}) \to 0$.
3. In particular, $\operatorname{Ext}(A, \mathbb{Z}) \to \operatorname{Ext}(B, \mathbb{Z})$ is always surjective, so if $\operatorname{Ext}(B, \mathbb{Z})$ is uncountable for some subgroup $B \subseteq A$, then $\operatorname{Ext}(A, \mathbb{Z})$ is uncountable.
4. Moreover, if $\operatorname{Hom}(B, \mathbb{Z})$ is countable, then uncountability of either $\operatorname{Hom}(C, \mathbb{Z})$ or $\operatorname{Ext}(C, \mathbb{Z})$ forces uncountability of $\operatorname{Hom}(A, \mathbb{Z})$ or $\operatorname{Ext}(A, \mathbb{Z})$: an uncountable $\operatorname{Hom}(C, \mathbb{Z})$ injects into $\operatorname{Hom}(A, \mathbb{Z})$, while an uncountable $\operatorname{Ext}(C, \mathbb{Z})$ modulo the countable image of $\operatorname{Hom}(B, \mathbb{Z})$ remains uncountable and injects into $\operatorname{Ext}(A, \mathbb{Z})$.
5. Assume for contradiction that both $\operatorname{Hom}(A, \mathbb{Z})$ and $\operatorname{Ext}(A, \mathbb{Z})$ are countable.
6. Fix any prime $p$ and consider the short exact sequence $0 \to pA \to A \to A/pA \to 0$.
7. Because multiplication by $p$ gives a surjection $A \twoheadrightarrow pA$, it induces an injection $\operatorname{Hom}(pA, \mathbb{Z}) \hookrightarrow \operatorname{Hom}(A, \mathbb{Z})$.
8. Since $\operatorname{Hom}(A, \mathbb{Z})$ is countable, $\operatorname{Hom}(pA, \mathbb{Z})$ is also countable.
9. By step 4 applied to $0 \to pA \to A \to A/pA \to 0$, $\operatorname{Ext}(A/pA, \mathbb{Z})$ must be countable.
10. Now $A/pA$ is a vector space over $\mathbb{F}_p$, hence isomorphic to $\bigoplus_{i \in I} \mathbb{Z}/p\mathbb{Z}$ for some index set $I$.
11. Using $\operatorname{Ext}(\bigoplus_{i \in I} G_i, \mathbb{Z}) \cong \prod_{i \in I} \operatorname{Ext}(G_i, \mathbb{Z})$ and $\operatorname{Ext}(\mathbb{Z}/p\mathbb{Z}, \mathbb{Z}) \cong \mathbb{Z}/p\mathbb{Z}$, we obtain $\operatorname{Ext}(A/pA, \mathbb{Z}) \cong \prod_{i \in I} \mathbb{Z}/p\mathbb{Z}$.
12. If $I$ were infinite, $\prod_{i \in I} \mathbb{Z}/p\mathbb{Z}$ would have cardinality at least $p^{\aleph_0} = 2^{\aleph_0}$ and hence be uncountable, contradicting step 9.
13. Thus $A/pA$ is finite for every prime $p$.
14. Fix a prime $p$ (for instance $p = 2$). Since $A/pA$ is finite, choose finitely many elements $b_1, \dots, b_r \in A$ whose cosets generate $A/pA$.
15. Let $B = \langle b_1, \dots, b_r \rangle \subseteq A$, and set $C = A / B$.
16. Because $B$ is finitely generated, $\operatorname{Hom}(B, \mathbb{Z})$ is finitely generated and hence countable.
17. By step 4 applied to $0 \to B \to A \to C \to 0$, both $\operatorname{Hom}(C, \mathbb{Z})$ and $\operatorname{Ext}(C, \mathbb{Z})$ must be countable.
18. Since $A$ is not finitely generated whereas $B$ is finitely generated, the quotient $C = A/B$ is nonzero (and in fact not finitely generated).
19. Because $B$ surjects onto $A/pA$, we have $A = B + pA$, which implies $C = pC$ (that is, $C$ is $p$-divisible).
20. Pick any nonzero element $c_0 \in C$.
21. Since $C = pC$, recursively choose elements $c_1, c_2, \dots \in C$ such that $p c_{k+1} = c_k$ for all $k \ge 0$.
22. Let $D = \langle c_0, c_1, c_2, \dots \rangle \subseteq C$.
23. There are two possibilities for the order of $c_0$ in $C$.
24. Case 1: $c_0$ has infinite order. Then the map $\mathbb{Z}[1/p] \to D$ sending $m / p^k \mapsto m c_k$ is an isomorphism $D \cong \mathbb{Z}[1/p]$.
25. From $0 \to \mathbb{Z} \to \mathbb{Z}[1/p] \to \mathbb{Z}(p^\infty) \to 0$, one obtains $\operatorname{Ext}(\mathbb{Z}[1/p], \mathbb{Z}) \cong \widehat{\mathbb{Z}}_p / \mathbb{Z}$, which is uncountable since the $p$-adic integers $\widehat{\mathbb{Z}}_p = \varprojlim \mathbb{Z}/p^n\mathbb{Z}$ have cardinality $2^{\aleph_0}$.
26. Case 2: $c_0$ has finite order. Replacing $c_0$ by a suitable multiple of order $p$, we have $p c_0 = 0$ and $p^k c_k = c_0 \neq 0$, so $c_k$ has order $p^{k+1}$ and $D \cong \mathbb{Z}(p^\infty) = \varinjlim \mathbb{Z}/p^k\mathbb{Z}$.
27. Using the projective resolution $0 \to \bigoplus_{k \ge 1} \mathbb{Z} \xrightarrow{\phi} \bigoplus_{k \ge 1} \mathbb{Z} \to \mathbb{Z}(p^\infty) \to 0$ with $\phi(e_k) = p e_k - e_{k-1}$ ($e_0 := 0$) yields $\operatorname{Ext}(\mathbb{Z}(p^\infty), \mathbb{Z}) \cong \widehat{\mathbb{Z}}_p$, which is uncountable.
28. In either case, $\operatorname{Ext}(D, \mathbb{Z})$ is uncountable.
29. By step 3 applied to $D \subseteq C$, $\operatorname{Ext}(C, \mathbb{Z})$ is uncountable, contradicting step 17.
30. Therefore at least one of $\operatorname{Hom}(A, \mathbb{Z})$ or $\operatorname{Ext}(A, \mathbb{Z})$ is uncountable.
