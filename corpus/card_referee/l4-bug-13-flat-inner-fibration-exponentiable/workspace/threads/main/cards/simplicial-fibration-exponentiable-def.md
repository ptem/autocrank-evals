+++
title = "Inner fibrations, equivalence-lifting fibrations, inner-horn flatness, and categorical exponentiability"
kind = "definition"
+++

## Statement

Let $\mathbf{sSet}$ denote the category of simplicial sets equipped with its standard categorical-equivalence class of weak equivalences (so a morphism $f : \mathcal{A} \to \mathcal{B}$ between quasicategories is a categorical equivalence if and only if it is fully faithful on right-pinched mapping Kan complexes $\operatorname{Hom}^R$ and essentially surjective on equivalence classes of objects in the homotopy category).
Let $J := N(\mathbf{I})$ denote the nerve of the contractible groupoid $\mathbf{I}$ with two objects $0, 1$ and a unique isomorphism between them. An edge $e : \Delta^1 \to \mathcal{A}$ in a quasicategory $\mathcal{A}$ is an **equivalence** if and only if it extends along $(0 \to 1) : \Delta^1 \hookrightarrow J$ to a map $J \to \mathcal{A}$.
For a morphism $U : \mathcal{E} \to \mathcal{C}$ of quasicategories:
- $U$ is an **inner fibration** if it has the right lifting property with respect to every inner horn inclusion $\Lambda^n_i \hookrightarrow \Delta^n$ ($n \ge 2$, $0 < i < n$). The saturation of the inner horn inclusions under pushouts, transfinite compositions, and retracts is the class of **inner anodyne** morphisms (every inner anodyne morphism is a monomorphism and a categorical equivalence).
- $U$ is an **equivalence-lifting inner fibration** if $U$ is an inner fibration that additionally has the right lifting property with respect to the vertex inclusion $\{1\} \hookrightarrow J$ (equivalently, every map $J \to \mathcal{C}$ together with a lift of $1$ to $\mathcal{E}$ extends to a lift $J \to \mathcal{E}$).
- $U$ is **inner-horn-flat** if $U$ is an inner fibration such that for every $n \ge 2$, every $0 < i < n$, and every $n$-simplex $\sigma : \Delta^n \to \mathcal{C}$, the base change $\Lambda^n_i \times_{\mathcal{C}} \mathcal{E} \hookrightarrow \Delta^n \times_{\mathcal{C}} \mathcal{E}$ is a categorical equivalence.
- $U$ is **categorically exponentiable** if for every categorical equivalence $f : K \to L$ of simplicial sets over $\mathcal{C}$, the base change $f \times_{\mathcal{C}} \mathrm{id}_{\mathcal{E}} : K \times_{\mathcal{C}} \mathcal{E} \to L \times_{\mathcal{C}} \mathcal{E}$ is a categorical equivalence.
