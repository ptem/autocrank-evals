+++
title = "Local-global norm principle for finite abelian extensions of number fields"
kind = "claim"
deps = ["lem-idele-class-norm-exact-seq", "lem-global-h1-idele-class-vanishing", "lem-sylow-primary-reduction", "lem-cyclic-cohomology-periodicity"]
+++

## Statement

Let $L / K$ be a finite abelian Galois extension of number fields. Then every $\alpha \in K^\times$ that is a local norm from $L_w^\times$ for every (finite and infinite) place $v$ of $K$ (with $w \mid v$) is a global norm from $L^\times$, i.e. $\mathfrak{K}(L / K) = 0$.

## Proof

1. Let $L / K$ be a finite abelian Galois extension of number fields with Galois group $G := \operatorname{Gal}(L / K)$.
2. Fix $\alpha \in K^\times \cap N_{L/K}(\mathbb{I}_L)$, i.e. $\alpha$ is a local norm at every place $v$ of $K$.
3. We must prove $\alpha \in N_{L/K}(L^\times)$, equivalently that the norm defect $\mathfrak{K}(L / K) = 0$.
4. By `lem-idele-class-norm-exact-seq`, $\mathfrak{K}(L / K)$ is the image of $\delta : \hat{H}^{-1}(G, C_L) \to \hat{H}^0(G, L^\times)$.
5. Therefore it suffices to prove $\hat{H}^{-1}(G, C_L) = 0$.
6. If $|G| = 1$, then $L = K$, $N_{L/K} = \mathrm{id}$, and $\mathfrak{K}(L / K) = 0$ immediately.
7. Assume $|G| > 1$, and let $\mathcal{P}(G)$ be the finite set of prime divisors $p \mid |G|$.
8. For each $p \in \mathcal{P}(G)$, let $G_p \le G$ be the unique Sylow $p$-subgroup of the abelian group $G$.
9. Then $G \cong \prod_{p \in \mathcal{P}(G)} G_p$, and each $G_p$ is a finite abelian $p$-group of order $p^{e_p}$ ($e_p \ge 1$).
10. By `lem-sylow-primary-reduction` for $M = C_L$ and $r = -1$, $\hat{H}^{-1}(G, C_L) = 0$ iff $\hat{H}^{-1}(G_p, C_L) = 0$ for every $p \in \mathcal{P}(G)$.
11. Fix an arbitrary prime $p \in \mathcal{P}(G)$ and let $E_p := L^{G_p}$ be the intermediate fixed field.
12. Since $L / K$ is Galois, $L / E_p$ is a finite Galois extension of number fields with Galois group $G_p$.
13. Moreover, the restricted $G_p$-module $C_L = \mathbb{I}_L / L^\times$ is the idele class group of $L$ over $E_p$.
14. Applying `lem-global-h1-idele-class-vanishing` to $L / E_p$ gives $\hat{H}^1(G_p, C_L) = 0$.
15. Note that `lem-global-h1-idele-class-vanishing` requires no cyclicity or ramification hypothesis on $L / E_p$.
16. Next compare $\hat{H}^{-1}(G_p, C_L)$ with $\hat{H}^1(G_p, C_L)$ via degree-2 periodicity.
17. Because $G$ is abelian, the Sylow $p$-subgroup $G_p$ is a $p$-primary abelian subgroup isolated from all prime-to-$p$ factors.
18. Applying `lem-cyclic-cohomology-periodicity` to the $p$-primary abelian group $H = G_p$ and $M = C_L$ at $r = -1$ gives $\hat{H}^{-1}(G_p, C_L) \cong \hat{H}^1(G_p, C_L)$.
19. Combining step 14 with step 18 immediately yields $\hat{H}^{-1}(G_p, C_L) = 0$.
20. Let us trace explicitly how `lem-sylow-primary-reduction` lifts this vanishing back from $G_p$ to $G$.
21. On the $p$-primary part $\hat{H}^{-1}(G, C_L)_{(p)}$, $\operatorname{Res}^G_{G_p} : \hat{H}^{-1}(G, C_L) \to \hat{H}^{-1}(G_p, C_L)$ is injective.
22. Indeed, $\operatorname{Cor}^G_{G_p} \circ \operatorname{Res}^G_{G_p}$ acts as multiplication by $[G : G_p]$, which is coprime to $p$.
23. Since $\hat{H}^{-1}(G_p, C_L) = 0$ (step 19), it follows that $\hat{H}^{-1}(G, C_L)_{(p)} = 0$.
24. Because $|G|$ annihilates $\hat{H}^{-1}(G, C_L)$, this group decomposes as $\bigoplus_{p \in \mathcal{P}(G)} \hat{H}^{-1}(G, C_L)_{(p)}$.
25. As $p \in \mathcal{P}(G)$ was arbitrary, every primary summand vanishes, so $\hat{H}^{-1}(G, C_L) = 0$.
26. Return to the exact sequence of `lem-idele-class-norm-exact-seq` for $L / K$:
27. $\bigoplus_v \hat{H}^{-1}(G_w, L_w^\times) \to \hat{H}^{-1}(G, C_L) \xrightarrow{\delta} \hat{H}^0(G, L^\times) \xrightarrow{\iota} \bigoplus_v \hat{H}^0(G_w, L_w^\times)$.
28. Since $\hat{H}^{-1}(G, C_L) = 0$ (step 25), we have $\operatorname{im}(\delta) = 0$.
29. By exactness at $\hat{H}^0(G, L^\times)$, $\ker(\iota) = \operatorname{im}(\delta) = 0$, so $\iota$ is injective.
30. By `def-idele-modified-cohomology`, $\hat{H}^0(G, L^\times) = K^\times / N_{L/K}(L^\times)$ and $\hat{H}^0(G_w, L_w^\times) = K_v^\times / N_{L_w / K_v}(L_w^\times)$.
31. Under $\iota$, the class $[\alpha] \in K^\times / N_{L/K}(L^\times)$ maps to the tuple of local classes $([\alpha]_v)_v$.
32. Since $\alpha$ is a local norm at every finite and infinite place $v$ of $K$ (step 2), $[\alpha]_v = 0$ for all $v$.
33. Thus $\iota([\alpha]) = 0$, and injectivity of $\iota$ (step 29) forces $[\alpha] = 0$ in $K^\times / N_{L/K}(L^\times)$.
34. Equivalently, $\alpha \in N_{L/K}(L^\times)$.
35. Check Archimedean places explicitly: if $v$ is real and $w \mid v$ is complex, $G_w \cong C_2$ and $N_{\mathbb{C}/\mathbb{R}}(\mathbb{C}^\times) = \mathbb{R}_{>0}$.
36. Since $\mathbb{I}_L$ includes all infinite places (`def-idele-modified-cohomology`), $\alpha \in N_{L/K}(\mathbb{I}_L)$ already enforces $\alpha > 0$ at every real place ramifying to complex.
37. If $v$ is complex or stays real in $L$, $G_w = 1$ and $\hat{H}^0(G_w, L_w^\times) = 0$ trivially.
38. Check also that `lem-idele-class-norm-exact-seq` uses one chosen $w \mid v$ per place $v$ of $K$, matching the induced-module decomposition of $\mathbb{I}_L$.
39. Specifically, the $G$-module $\prod_{w' \mid v} L_{w'}^\times$ is coinduced from the $G_w$-module $L_w^\times$, so coinduced-module isomorphism gives $\hat{H}^r(G, \prod_{w' \mid v} L_{w'}^\times) \cong \hat{H}^r(G_w, L_w^\times)$.
40. Therefore $\ker(\iota) = \mathfrak{K}(L / K) = 0$ for every finite abelian Galois extension $L / K$ of number fields.
