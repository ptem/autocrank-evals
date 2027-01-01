+++
title = "Categorical exponentiability of inner-horn-flat equivalence-lifting inner fibrations"
kind = "claim"
deps = ["simplicial-fibration-exponentiable-def", "flat-pullback-preserves-inner-anodyne", "equiv-lifting-pullback-cat-equiv"]
+++

## Statement

Let $U : \mathcal{E} \to \mathcal{C}$ be an inner-horn-flat equivalence-lifting inner fibration of quasicategories. Then $U$ is categorically exponentiable: for every categorical equivalence $f : K \to L$ of simplicial sets over $\mathcal{C}$, the base change $f \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}} : K \times_{\mathcal{C}} \mathcal{E} \to L \times_{\mathcal{C}} \mathcal{E}$ is a categorical equivalence.

## Proof

1. Let $f : K \to L$ be an arbitrary categorical equivalence of simplicial sets over $\mathcal{C}$, with structure morphisms $q_K : K \to \mathcal{C}$ and $q_L : L \to \mathcal{C}$ satisfying $q_L \circ f = q_K$.
2. We first construct inner-anodyne fibrant replacements of $K$ and $L$ over $\mathcal{C}$ by applying the small object argument to the set of inner horn inclusions $\{\Lambda^n_i \hookrightarrow \Delta^n : n \ge 2,\; 0 < i < n\}$.
3. Specifically, factoring $q_K : K \to \mathcal{C}$ yields an inner anodyne morphism $i_K : K \hookrightarrow \mathcal{A}$ followed by an inner fibration $p_{\mathcal{A}} : \mathcal{A} \to \mathcal{C}$ with $p_{\mathcal{A}} \circ i_K = q_K$.
4. Likewise, factoring $q_L : L \to \mathcal{C}$ yields an inner anodyne morphism $i_L : L \hookrightarrow \mathcal{B}$ followed by an inner fibration $p_{\mathcal{B}} : \mathcal{B} \to \mathcal{C}$ with $p_{\mathcal{B}} \circ i_L = q_L$.
5. Because $\mathcal{C}$ is a quasicategory and both $p_{\mathcal{A}} : \mathcal{A} \to \mathcal{C}$ and $p_{\mathcal{B}} : \mathcal{B} \to \mathcal{C}$ are inner fibrations, both $\mathcal{A}$ and $\mathcal{B}$ are quasicategories.
6. Consider the lifting square formed by the inner anodyne morphism $i_K : K \hookrightarrow \mathcal{A}$ on the left, the inner fibration $p_{\mathcal{B}} : \mathcal{B} \to \mathcal{C}$ on the right, $i_L \circ f : K \to \mathcal{B}$ on the top, and $p_{\mathcal{A}} : \mathcal{A} \to \mathcal{C}$ on the bottom.
7. Verify commutativity of this outer square: $p_{\mathcal{B}} \circ (i_L \circ f) = q_L \circ f = q_K = p_{\mathcal{A}} \circ i_K$.
8. Because every inner anodyne morphism has the left lifting property with respect to every inner fibration, there exists a diagonal filler $\tilde{f} : \mathcal{A} \to \mathcal{B}$ making both triangles commute: $\tilde{f} \circ i_K = i_L \circ f$ and $p_{\mathcal{B}} \circ \tilde{f} = p_{\mathcal{A}}$.
9. In particular, $\tilde{f} : \mathcal{A} \to \mathcal{B}$ is a morphism of quasicategories over $\mathcal{C}$.
10. Observe that $i_K$ and $i_L$ are inner anodyne and hence categorical equivalences, and $f$ is a categorical equivalence by hypothesis.
11. From the commutative square $\tilde{f} \circ i_K = i_L \circ f$, applying the 2-out-of-3 property of categorical equivalences first to $i_L \circ f$ and then to $\tilde{f} \circ i_K$ shows that $\tilde{f} : \mathcal{A} \to \mathcal{B}$ is a categorical equivalence over $\mathcal{C}$.
12. Now apply the base-change functor $U^* = - \times_{\mathcal{C}} \mathcal{E}$ to the commutative square $\tilde{f} \circ i_K = i_L \circ f$ in $\mathbf{sSet}_{/\mathcal{C}}$.
13. Because $U^*$ is a functor, we obtain a commutative square in $\mathbf{sSet}$: $\tilde{f}_{\mathcal{E}} \circ (i_K)_{\mathcal{E}} = (i_L)_{\mathcal{E}} \circ f_{\mathcal{E}},$ where $f_{\mathcal{E}} := f \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}}$, $\tilde{f}_{\mathcal{E}} := \tilde{f} \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}}$, $(i_K)_{\mathcal{E}} := i_K \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}}$, and $(i_L)_{\mathcal{E}} := i_L \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}}$.
14. Because $U : \mathcal{E} \to \mathcal{C}$ is an inner-horn-flat inner fibration and $i_K : K \hookrightarrow \mathcal{A}$ is an inner anodyne morphism over $\mathcal{C}$, `flat-pullback-preserves-inner-anodyne` implies that $(i_K)_{\mathcal{E}} : K \times_{\mathcal{C}} \mathcal{E} \hookrightarrow \mathcal{A} \times_{\mathcal{C}} \mathcal{E}$ is a categorical equivalence.
15. By the exact same application of `flat-pullback-preserves-inner-anodyne` to $i_L : L \hookrightarrow \mathcal{B}$, the morphism $(i_L)_{\mathcal{E}} : L \times_{\mathcal{C}} \mathcal{E} \hookrightarrow \mathcal{B} \times_{\mathcal{C}} \mathcal{E}$ is also a categorical equivalence.
16. Next examine the bottom morphism $\tilde{f}_{\mathcal{E}} : \mathcal{A} \times_{\mathcal{C}} \mathcal{E} \to \mathcal{B} \times_{\mathcal{C}} \mathcal{E}$ between the pullback quasicategories.
17. Because $p_{\mathcal{A}} : \mathcal{A} \to \mathcal{C}$ and $p_{\mathcal{B}} : \mathcal{B} \to \mathcal{C}$ are inner fibrations, $U : \mathcal{E} \to \mathcal{C}$ is an equivalence-lifting inner fibration by hypothesis, and $\tilde{f} : \mathcal{A} \to \mathcal{B}$ is a categorical equivalence over $\mathcal{C}$, all hypotheses of `equiv-lifting-pullback-cat-equiv` hold and show that $\tilde{f}_{\mathcal{E}}$ is a categorical equivalence.
18. Returning to the commutative square $\tilde{f}_{\mathcal{E}} \circ (i_K)_{\mathcal{E}} = (i_L)_{\mathcal{E}} \circ f_{\mathcal{E}}$, since both $(i_K)_{\mathcal{E}}$ and $\tilde{f}_{\mathcal{E}}$ are categorical equivalences, their composite $(i_L)_{\mathcal{E}} \circ f_{\mathcal{E}}$ is a categorical equivalence.
19. Finally, since both $(i_L)_{\mathcal{E}}$ and $(i_L)_{\mathcal{E}} \circ f_{\mathcal{E}}$ are categorical equivalences, the 2-out-of-3 property implies that $f_{\mathcal{E}} = f \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}} : K \times_{\mathcal{C}} \mathcal{E} \to L \times_{\mathcal{C}} \mathcal{E}$ is a categorical equivalence.
20. Since $f : K \to L$ was an arbitrary categorical equivalence over $\mathcal{C}$, $U : \mathcal{E} \to \mathcal{C}$ is categorically exponentiable.
