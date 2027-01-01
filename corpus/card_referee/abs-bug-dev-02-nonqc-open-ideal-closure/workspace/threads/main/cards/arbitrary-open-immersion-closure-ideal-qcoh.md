+++
title = "Quasi-coherence of scheme-theoretic closure ideals for arbitrary open immersions"
kind = "claim"
sources = ["ref-ag#qcoh-affine"]
+++

## Statement

Let $X$ be a scheme, let $j : U \hookrightarrow X$ be an arbitrary open immersion (not assumed quasi-compact), and let $\mathcal{I} \subseteq \mathcal{O}_U$ be a quasi-coherent sheaf of ideals on $U$. Then the ideal sheaf $\mathcal{J} := \ker(\mathcal{O}_X \to j_*(\mathcal{O}_U / \mathcal{I}))$ is quasi-coherent on $X$.

## Proof

1. Quasi-coherence is local on $X$, so we may replace $X$ by an affine open subscheme $V = \operatorname{Spec}(A)$ and $U$ by $U \cap V$. Cover the open subset $U \cap V \subseteq \operatorname{Spec}(A)$ by principal affine opens $U \cap V = \bigcup_{\alpha \in \Lambda} D(f_\alpha)$ ($f_\alpha \in A$).
2. Since $\mathcal{F} := \mathcal{O}_U / \mathcal{I}$ is quasi-coherent on $U$, by Proposition 1.1 of `ref-ag#qcoh-affine` its sections on each affine open $D(f_\alpha)$ form an $A_{f_\alpha}$-module $M_\alpha = \mathcal{F}(D(f_\alpha))$, and for any $g \in A$, $\mathcal{F}(D(f_\alpha) \cap D(g)) = \mathcal{F}(D(f_\alpha g)) \cong (M_\alpha)_g$.
3. By the sheaf axiom on the open cover $\{D(f_\alpha)\}_{\alpha \in \Lambda}$ of $U \cap V$, the restriction map $\mathcal{F}(U \cap V) \hookrightarrow \prod_{\alpha \in \Lambda} M_\alpha$ is injective; hence the global ideal $J := \mathcal{J}(V)$ equals $\ker\!\left(A \to \prod_{\alpha \in \Lambda} M_\alpha\right)$, and similarly for every $g \in A$, $\mathcal{J}(D(g)) = \ker\!\left(A_g \to \prod_{\alpha \in \Lambda} (M_\alpha)_g\right)$.
4. Because localization $(- )_g = A_g \otimes_A (-)$ is an exact functor on $A$-modules, it preserves kernels and commutes with arbitrary products; therefore localizing the left-exact sequence $0 \to J \to A \to \prod_{\alpha \in \Lambda} M_\alpha$ at $g$ yields $J_g = \ker\!\left(A_g \to \left(\prod_{\alpha \in \Lambda} M_\alpha\right)_g\right) = \ker\!\left(A_g \to \prod_{\alpha \in \Lambda} (M_\alpha)_g\right) = \mathcal{J}(D(g))$.
5. Since $\mathcal{J}(D(g)) = J_g$ canonically for all $g \in A$, $\mathcal{J}|_V \cong \widetilde{J}$ is quasi-coherent.
