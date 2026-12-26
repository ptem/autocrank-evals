+++
title = "Fiberwise equivalences between isofibrations of categories"
kind = "claim"
+++

## Statement

Call a functor $q : \mathcal{E} \to \mathcal{S}$ an isofibration if for every object $e \in \mathcal{E}$ and every isomorphism $\alpha : q(e) \xrightarrow{\sim} s'$ in $\mathcal{S}$, there exists an isomorphism $\tilde{\alpha} : e \xrightarrow{\sim} e'$ in $\mathcal{E}$ with $q(\tilde{\alpha}) = \alpha$.
Let $q' : \mathcal{C}' \to \mathcal{S}$ and $q : \mathcal{C} \to \mathcal{S}$ be isofibrations of categories, and let $F : \mathcal{C}' \to \mathcal{C}$ be a functor satisfying $q \circ F = q'$.
If for every object $s \in \mathcal{S}$ the induced functor on fibers $F_s : \mathcal{C}'_s \to \mathcal{C}_s$ is an equivalence of categories, then $F$ is an equivalence of categories.

## Proof

We verify that $F$ is essentially surjective and fully faithful.
For essential surjectivity, take any $c \in \mathcal{C}$ and set $s = q(c)$. Since $F_s : \mathcal{C}'_s \to \mathcal{C}_s$ is an equivalence, there exists $c' \in \mathcal{C}'_s$ with $F(c') \cong c$ in $\mathcal{C}_s$, hence in $\mathcal{C}$.
For fullness and faithfulness, fix objects $c'_0, c'_1 \in \mathcal{C}'$ lying over $s_0 = q'(c'_0)$ and $s_1 = q'(c'_1)$, and let $u : F(c'_0) \to F(c'_1)$ be any morphism in $\mathcal{C}$ lying over $\beta = q(u) : s_0 \to s_1$.
Using the isofibration property of $q'$, lift $\beta : s_0 \to s_1$ to a morphism $\tilde{\beta} : c'_0 \to \tilde{c}'_1$ in $\mathcal{C}'$ lying over $\beta$ so that $u$ factors through $F(\tilde{\beta})$ followed by a morphism $v : F(\tilde{c}'_1) \to F(c'_1)$ in the fiber $\mathcal{C}_{s_1}$.
Because $F_{s_1} : \mathcal{C}'_{s_1} \to \mathcal{C}_{s_1}$ is fully faithful, $v$ lifts uniquely to a fiber morphism in $\mathcal{C}'_{s_1}$, showing that $F$ is full and faithful.
Hence $F$ is an equivalence of categories.
