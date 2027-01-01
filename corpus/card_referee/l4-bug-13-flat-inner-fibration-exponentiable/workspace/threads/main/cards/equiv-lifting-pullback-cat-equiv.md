+++
title = "Base change of a categorical equivalence of quasicategories along an equivalence-lifting inner fibration"
kind = "claim"
deps = ["simplicial-fibration-exponentiable-def"]
+++

## Statement

Let $p_{\mathcal{A}} : \mathcal{A} \to \mathcal{C}$, $p_{\mathcal{B}} : \mathcal{B} \to \mathcal{C}$, and $U : \mathcal{E} \to \mathcal{C}$ be inner fibrations of quasicategories, and suppose in addition that $U$ is an **equivalence-lifting inner fibration**. If $\tilde{f} : \mathcal{A} \to \mathcal{B}$ is a categorical equivalence over $\mathcal{C}$, then the base change
$$\tilde{f}_{\mathcal{E}} := \tilde{f} \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}} : \mathcal{A} \times_{\mathcal{C}} \mathcal{E} \to \mathcal{B} \times_{\mathcal{C}} \mathcal{E}$$
is a categorical equivalence.

## Proof

1. Because the pullback of an inner fibration is an inner fibration and inner fibrations are closed under composition, $\mathcal{A} \times_{\mathcal{C}} \mathcal{E} \to \mathcal{C}$ and $\mathcal{B} \times_{\mathcal{C}} \mathcal{E} \to \mathcal{C}$ are inner fibrations; since $\mathcal{C}$ is a quasicategory, both $\mathcal{A} \times_{\mathcal{C}} \mathcal{E}$ and $\mathcal{B} \times_{\mathcal{C}} \mathcal{E}$ are quasicategories.
2. Therefore $\tilde{f}_{\mathcal{E}}$ is a categorical equivalence if and only if it is fully faithful on right-pinched mapping Kan complexes $\operatorname{Hom}^R$ and essentially surjective on objects.
3. First verify full faithfulness. Fix any two vertices $x_1 = (A_1, E_1)$ and $x_2 = (A_2, E_2)$ in $\mathcal{A} \times_{\mathcal{C}} \mathcal{E}$, and set $C_k := p_{\mathcal{A}}(A_k) = U(E_k)$ for $k = 1, 2$.
4. Because the right-pinched mapping space functor preserves pullbacks of simplicial sets, we have canonical isomorphisms $\operatorname{Hom}^R_{\mathcal{A} \times_{\mathcal{C}} \mathcal{E}}(x_1, x_2) \cong \operatorname{Hom}^R_{\mathcal{A}}(A_1, A_2) \times_{\operatorname{Hom}^R_{\mathcal{C}}(C_1, C_2)} \operatorname{Hom}^R_{\mathcal{E}}(E_1, E_2)$ and $\operatorname{Hom}^R_{\mathcal{B} \times_{\mathcal{C}} \mathcal{E}}(\tilde{f}_{\mathcal{E}}(x_1), \tilde{f}_{\mathcal{E}}(x_2)) \cong \operatorname{Hom}^R_{\mathcal{B}}(\tilde{f}(A_1), \tilde{f}(A_2)) \times_{\operatorname{Hom}^R_{\mathcal{C}}(C_1, C_2)} \operatorname{Hom}^R_{\mathcal{E}}(E_1, E_2).$
5. Because $p_{\mathcal{A}}$, $p_{\mathcal{B}}$, and $U$ are inner fibrations of quasicategories, all three projection maps from $\operatorname{Hom}^R_{\mathcal{A}}(A_1, A_2)$, $\operatorname{Hom}^R_{\mathcal{B}}(\tilde{f}(A_1), \tilde{f}(A_2))$, and $\operatorname{Hom}^R_{\mathcal{E}}(E_1, E_2)$ to the Kan complex $\operatorname{Hom}^R_{\mathcal{C}}(C_1, C_2)$ are Kan fibrations of Kan complexes.
6. Since $\tilde{f}$ is fully faithful, $\operatorname{Hom}^R_{\mathcal{A}}(A_1, A_2) \to \operatorname{Hom}^R_{\mathcal{B}}(\tilde{f}(A_1), \tilde{f}(A_2))$ is a homotopy equivalence of Kan complexes over $\operatorname{Hom}^R_{\mathcal{C}}(C_1, C_2)$.
7. Comparing the long exact sequences of homotopy groups of these two Kan fibrations over every basepoint $g \in \operatorname{Hom}^R_{\mathcal{C}}(C_1, C_2)$ via the five-lemma shows that the induced map on every fiber over $g$ is a weak homotopy equivalence of Kan complexes.
8. Pulling back a fiberwise weak homotopy equivalence between Kan fibrations along the Kan fibration $\operatorname{Hom}^R_{\mathcal{E}}(E_1, E_2) \to \operatorname{Hom}^R_{\mathcal{C}}(C_1, C_2)$ preserves each fiber up to canonical isomorphism and therefore induces a weak homotopy equivalence (hence homotopy equivalence) between the total Kan complexes $\operatorname{Hom}^R_{\mathcal{A} \times_{\mathcal{C}} \mathcal{E}}(x_1, x_2)$ and $\operatorname{Hom}^R_{\mathcal{B} \times_{\mathcal{C}} \mathcal{E}}(\tilde{f}_{\mathcal{E}}(x_1), \tilde{f}_{\mathcal{E}}(x_2))$.
9. Thus $\tilde{f}_{\mathcal{E}}$ is fully faithful.
10. Next verify essential surjectivity. Let $(B, E)$ be an arbitrary vertex of $\mathcal{B} \times_{\mathcal{C}} \mathcal{E}$, so $p_{\mathcal{B}}(B) = U(E) \in \mathcal{C}$.
11. Because $\tilde{f} : \mathcal{A} \to \mathcal{B}$ is essentially surjective, there exist a vertex $A \in \mathcal{A}$ and an equivalence $\alpha : \tilde{f}(A) \xrightarrow{\sim} B$ in $\mathcal{B}$.
12. By the characterization of equivalences in `simplicial-fibration-exponentiable-def`, extend $\alpha$ to a morphism $\hat{\alpha} : J \to \mathcal{B}$ sending $0 \mapsto \tilde{f}(A)$, $1 \mapsto B$, and $(0 \to 1) \mapsto \alpha$.
13. Composing with $p_{\mathcal{B}}$ gives a morphism $p_{\mathcal{B}} \circ \hat{\alpha} : J \to \mathcal{C}$ sending $1 \mapsto p_{\mathcal{B}}(B) = U(E)$ and $0 \mapsto p_{\mathcal{B}}(\tilde{f}(A)) = p_{\mathcal{A}}(A)$.
14. Because $U : \mathcal{E} \to \mathcal{C}$ is an equivalence-lifting inner fibration, it has the right lifting property with respect to $\{1\} \hookrightarrow J$, yielding a lift $\hat{\beta} : J \to \mathcal{E}$ such that $\hat{\beta}(1) = E$ and $U \circ \hat{\beta} = p_{\mathcal{B}} \circ \hat{\alpha}$.
15. Set $E' := \hat{\beta}(0) \in \mathcal{E}$; then $U(E') = p_{\mathcal{B}}(\hat{\alpha}(0)) = p_{\mathcal{A}}(A)$, so $(A, E')$ is a vertex of $\mathcal{A} \times_{\mathcal{C}} \mathcal{E}$.
16. The pair $(\hat{\alpha}, \hat{\beta}) : J \to \mathcal{B} \times_{\mathcal{C}} \mathcal{E}$ is a well-defined morphism of simplicial sets sending $0 \mapsto (\tilde{f}(A), E') = \tilde{f}_{\mathcal{E}}(A, E')$ and $1 \mapsto (B, E)$, witnessing an equivalence $\tilde{f}_{\mathcal{E}}(A, E') \xrightarrow{\sim} (B, E)$ in $\mathcal{B} \times_{\mathcal{C}} \mathcal{E}$.
17. Hence $\tilde{f}_{\mathcal{E}}$ is both fully faithful and essentially surjective, so it is a categorical equivalence.
