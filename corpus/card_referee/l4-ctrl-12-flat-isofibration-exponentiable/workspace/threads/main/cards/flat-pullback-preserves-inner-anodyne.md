+++
title = "Base change along an inner-horn-flat fibration sends inner anodyne maps to categorical equivalences"
kind = "lemma"
deps = ["simplicial-fibration-exponentiable-def"]
+++

## Statement

Let $U : \mathcal{E} \to \mathcal{C}$ be an inner-horn-flat inner fibration of quasicategories. For every inner anodyne morphism $i : K \hookrightarrow L$ of simplicial sets over $\mathcal{C}$, the base change
$$i_{\mathcal{E}} := i \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}} : K \times_{\mathcal{C}} \mathcal{E} \hookrightarrow L \times_{\mathcal{C}} \mathcal{E}$$
is a categorical equivalence.

## Proof

1. Let $\mathcal{W}_U$ be the class of monomorphisms $i : K \hookrightarrow L$ in $\mathbf{sSet}_{/\mathcal{C}}$ whose base change $i \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}} : K \times_{\mathcal{C}} \mathcal{E} \hookrightarrow L \times_{\mathcal{C}} \mathcal{E}$ is a categorical equivalence.
2. Observe first that because base change $U^* = - \times_{\mathcal{C}} \mathcal{E} : \mathbf{sSet}_{/\mathcal{C}} \to \mathbf{sSet}_{/\mathcal{E}}$ is a left adjoint (specifically, in the presheaf topos $\mathbf{sSet}_{/\mathcal{C}}$, finite limits commute with colimits and every pullback functor preserves colimits, monomorphisms, and retracts), $U^*$ preserves pushouts, transfinite compositions, monomorphisms, and retracts.
3. In $\mathbf{sSet}$, the class of trivial cofibrations of the categorical model structure—namely, monomorphisms that are categorical equivalences—is saturated: it is closed under pushouts, transfinite compositions, and retracts.
4. Let $i : K \hookrightarrow L$ be a pushout in $\mathbf{sSet}_{/\mathcal{C}}$ of a morphism $i_0 \in \mathcal{W}_U$. Because $U^*$ preserves pushouts and monomorphisms, $U^*(i)$ is a pushout of the monomorphism-and-categorical-equivalence $U^*(i_0)$, hence $U^*(i)$ is a monomorphism and a categorical equivalence, so $i \in \mathcal{W}_U$.
5. Similarly, let $i : K_0 \hookrightarrow \operatorname{colim}_{\alpha < \lambda} K_\alpha$ be a transfinite composition of morphisms in $\mathcal{W}_U$. Because $U^*$ preserves transfinite colimits and monomorphisms, $U^*(i)$ is a transfinite composition of trivial cofibrations, hence a categorical equivalence, so $i \in \mathcal{W}_U$.
6. Likewise, if $i$ is a retract of $i' \in \mathcal{W}_U$ in $\mathbf{sSet}_{/\mathcal{C}}$, then $U^*(i)$ is a retract of $U^*(i')$, hence a monomorphism and a categorical equivalence, so $i \in \mathcal{W}_U$.
7. Thus $\mathcal{W}_U$ is closed under pushouts, transfinite compositions, and retracts in $\mathbf{sSet}_{/\mathcal{C}}$.
8. By hypothesis, $U$ is inner-horn-flat, so every generating inner horn inclusion $\Lambda^n_i \hookrightarrow \Delta^n$ over $\mathcal{C}$ ($n \ge 2$, $0 < i < n$) belongs to $\mathcal{W}_U$.
9. Since the class of inner anodyne morphisms over $\mathcal{C}$ is the smallest class containing all inner horn inclusions over $\mathcal{C}$ and closed under pushouts, transfinite compositions, and retracts, every inner anodyne morphism over $\mathcal{C}$ lies in $\mathcal{W}_U$.
