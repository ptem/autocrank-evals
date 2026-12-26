+++
title = "Localization commutes with Hom for finitely generated modules"
kind = "claim"
deps = ["localized-hom-fg-injective", "left-exact-four-lemma"]
+++

## Statement

Let $R$ be a commutative ring, $S \subseteq R$ a multiplicative subset, $M$ a finitely generated $R$-module, and $N$ any $R$-module.
Then the canonical $S^{-1}R$-linear map $\alpha_M : S^{-1}\operatorname{Hom}_R(M, N) \to \operatorname{Hom}_{S^{-1}R}(S^{-1}M, S^{-1}N)$, $\frac{\varphi}{s} \mapsto \left(\frac{m}{t} \mapsto \frac{\varphi(m)}{st}\right)$, is an isomorphism.

## Proof

1. Fix a finite generating set $m_1, \dots, m_n$ of $M$ over $R$, and let $\pi : R^n \twoheadrightarrow M$ be the corresponding $R$-linear surjection sending the $j$-th standard basis vector $e_j$ to $m_j$.
2. Set $K := \ker(\pi) \subseteq R^n$, yielding a short exact sequence of $R$-modules $0 \to K \xrightarrow{\iota} R^n \xrightarrow{\pi} M \to 0$.
3. Applying the contravariant left-exact functor $\operatorname{Hom}_R(-, N)$ produces an exact sequence of $R$-modules $0 \to \operatorname{Hom}_R(M, N) \xrightarrow{\pi^*} \operatorname{Hom}_R(R^n, N) \xrightarrow{\iota^*} \operatorname{Hom}_R(K, N)$.
4. Because localization $S^{-1}(-)$ is an exact functor from $R$-modules to $S^{-1}R$-modules, localizing step 3 gives an exact sequence of $S^{-1}R$-modules: $0 \to S^{-1}\operatorname{Hom}_R(M, N) \xrightarrow{S^{-1}\pi^*} S^{-1}\operatorname{Hom}_R(R^n, N) \xrightarrow{S^{-1}\iota^*} S^{-1}\operatorname{Hom}_R(K, N)$.
5. Localizing the presentation $0 \to K \to R^n \to M \to 0$ also produces an exact sequence $0 \to S^{-1}K \xrightarrow{S^{-1}\iota} S^{-1}R^n \xrightarrow{S^{-1}\pi} S^{-1}M \to 0$.
6. Applying the left-exact functor $\operatorname{Hom}_{S^{-1}R}(-, S^{-1}N)$ to step 5 yields a second exact sequence of $S^{-1}R$-modules: $0 \to \operatorname{Hom}_{S^{-1}R}(S^{-1}M, S^{-1}N) \xrightarrow{(S^{-1}\pi)^*} \operatorname{Hom}_{S^{-1}R}(S^{-1}R^n, S^{-1}N) \xrightarrow{(S^{-1}\iota)^*} \operatorname{Hom}_{S^{-1}R}(S^{-1}K, S^{-1}N)$.
7. Verify naturality of $\alpha_P$ in $P$: for any $R$-linear map $u : P \to Q$, $\varphi \in \operatorname{Hom}_R(Q, N)$, $s, t \in S$, and $p \in P$, we have $((S^{-1}u)^*(\alpha_Q(\varphi/s)))(p/t) = \alpha_Q(\varphi/s)(u(p)/t) = \frac{\varphi(u(p))}{st} = \alpha_P((u^*\varphi)/s)(p/t)$.
8. Applying naturality to $\pi : R^n \to M$ and $\iota : K \to R^n$ yields a commutative diagram of $S^{-1}R$-modules whose top and bottom rows are the exact sequences of steps 4 and 6, and whose vertical maps are $\alpha_M$, $\alpha_{R^n}$, and $\alpha_K$.
9. Inspect the vertical maps $\alpha_{R^n}$ and $\alpha_K$ using `localized-hom-fg-injective`.
10. Since $R^n$ is a free $R$-module of finite rank $n$, `localized-hom-fg-injective` guarantees that the middle vertical map $\alpha_{R^n}$ is an isomorphism of $S^{-1}R$-modules.
11. Next consider the relation submodule $K = \ker(\pi) \subseteq R^n$.
12. Because $K$ is a submodule of the finitely generated module $R^n$ of rank $n$, applying `localized-hom-fg-injective` to $P = K$ implies that the rightmost vertical map $\alpha_K : S^{-1}\operatorname{Hom}_R(K, N) \to \operatorname{Hom}_{S^{-1}R}(S^{-1}K, S^{-1}N)$ is injective.
13. Now check all hypotheses of `left-exact-four-lemma` over $A = S^{-1}R$ with $U_1 = S^{-1}\operatorname{Hom}_R(M, N)$, $U_2 = S^{-1}\operatorname{Hom}_R(R^n, N)$, $U_3 = S^{-1}\operatorname{Hom}_R(K, N)$ and the corresponding bottom modules $V_1, V_2, V_3$.
14. Both rows are left exact by steps 4 and 6, and the squares commute by steps 7-8.
15. The middle vertical map $f_2 = \alpha_{R^n}$ is an isomorphism by step 10.
16. The right vertical map $f_3 = \alpha_K$ is injective by step 12.
17. By `left-exact-four-lemma`, the leftmost vertical map $f_1 = \alpha_M$ is an isomorphism of $S^{-1}R$-modules.
18. Explicitly, any $\psi \in \operatorname{Hom}_{S^{-1}R}(S^{-1}M, S^{-1}N)$ pulls back along $(S^{-1}\pi)^*$ to $\alpha_{R^n}(\Phi/s)$, and injectivity of $\alpha_K$ forces $(\iota^*\Phi)/s = 0$, so $t\Phi|_K = 0$ for some $t \in S$ and $t\Phi$ factors through $M$ to give a preimage of $\psi$.
19. Hence $\alpha_M$ is an isomorphism.
