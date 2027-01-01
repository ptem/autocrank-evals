+++
title = "Colimits in a functor category are necessarily levelwise"
kind = "claim"
deps = ["functor-colimit-def", "levelwise-colimit-implies-global"]
+++

## Statement

Let $K$ and $B$ be small categories and let $\mathcal{C}$ be an arbitrary locally small category.
If $(L, \lambda)$ is a colimit cocone of a diagram $F : K \to \operatorname{Fun}(B, \mathcal{C})$ in $\operatorname{Fun}(B, \mathcal{C})$, then $(L, \lambda)$ is a levelwise colimit.

## Proof

1. Fix an arbitrary object $b_0 \in B$; we must prove that $(L(b_0), (\lambda_{k,b_0})_{k \in K})$ is a colimit of $\operatorname{ev}_{b_0} \circ F$ in $\mathcal{C}$.
2. Because $K$ and $B$ are small categories, for every object $b \in B$ the hom-set $S(b) := \operatorname{Hom}_B(b, b_0)$ is a small set.
3. For any morphism $u : b \to b'$ in $B$, precomposition with $u$ defines a map of small sets $u^* : S(b') \to S(b)$, $v \mapsto v \circ u$.
4. Clearly $(\mathrm{id}_b)^* = \mathrm{id}_{S(b)}$ and $(u' \circ u)^* = u^* \circ (u')^*$ for composable morphisms $u : b \to b'$ and $u' : b' \to b''$ in $B$, so $S : B^{\mathrm{op}} \to \mathbf{Set}$ is a contravariant presheaf on $B$.
5. Recall that in any category $\mathcal{C}$, a cocone $(L(b_0), (\lambda_{k,b_0}))$ is a colimit of $\operatorname{ev}_{b_0} \circ F$ if and only if for every object $X \in \mathcal{C}$ the map $\Phi_X : \operatorname{Hom}_{\mathcal{C}}(L(b_0), X) \to \operatorname{Cocone}(\operatorname{ev}_{b_0} \circ F, X)$ sending $\psi \mapsto (\psi \circ \lambda_{k,b_0})_{k \in K}$ is a bijection.
6. Similarly, by hypothesis that $(L, \lambda)$ is a colimit of $F$ in $\operatorname{Fun}(B, \mathcal{C})$, for every functor $G \in \operatorname{Fun}(B, \mathcal{C})$ the canonical map $\Psi_G : \operatorname{Nat}(L, G) \to \operatorname{Cocone}(F, G)$ sending $\theta \mapsto (\theta \circ \lambda_k)_{k \in K}$ is a bijection.
7. Notice that a functor $\operatorname{ev}_{b_0} : \operatorname{Fun}(B, \mathcal{C}) \to \mathcal{C}$ preserves every existing colimit of $F$ provided there exists a right adjoint $R : \mathcal{C} \to \operatorname{Fun}(B, \mathcal{C})$ to $\operatorname{ev}_{b_0}$, i.e., a family of natural bijections $\operatorname{Hom}_{\mathcal{C}}(H(b_0), X) \cong \operatorname{Nat}(H, R(X))$ natural in $H \in \operatorname{Fun}(B, \mathcal{C})$ and $X \in \mathcal{C}$.
8. Indeed, suppose such an adjunction bijection $\alpha_{H, X} : \operatorname{Hom}_{\mathcal{C}}(H(b_0), X) \xrightarrow{\sim} \operatorname{Nat}(H, R(X))$ exists.
9. Then for any object $X \in \mathcal{C}$ and any cocone $(\mu_k : F(k)(b_0) \to X)_{k \in K}$ under $\operatorname{ev}_{b_0} \circ F$, applying $\alpha_{F(k), X}$ to each $\mu_k$ produces natural transformations $\tilde{\mu}_k := \alpha_{F(k), X}(\mu_k) : F(k) \to R(X)$.
10. For every morphism $f : k \to k'$ in $K$, naturality of $\alpha$ in the first argument yields $\tilde{\mu}_{k'} \circ F(f) = \alpha_{F(k'), X}(\mu_{k'}) \circ F(f) = \alpha_{F(k), X}(\mu_{k'} \circ F(f)_{b_0}) = \alpha_{F(k), X}(\mu_k) = \tilde{\mu}_k$.
11. Thus $(R(X), (\tilde{\mu}_k)_{k \in K})$ is a cocone under $F$ in $\operatorname{Fun}(B, \mathcal{C})$, and the map $(\mu_k) \mapsto (\tilde{\mu}_k)$ is a bijection between $\operatorname{Cocone}(\operatorname{ev}_{b_0} \circ F, X)$ and $\operatorname{Cocone}(F, R(X))$ with inverse given by $\alpha_{F(k), X}^{-1}$.
12. Moreover, for any morphism $\psi : L(b_0) \to X$ in $\mathcal{C}$, naturality of $\alpha$ along $\lambda_k : F(k) \to L$ gives $\alpha_{L, X}(\psi) \circ \lambda_k = \alpha_{F(k), X}(\psi \circ \lambda_{k, b_0})$.
13. Hence the square relating $\Phi_X$ and $\Psi_{R(X)}$ via the bijections $\alpha_{L, X}$ and $(\alpha_{F(k), X})_k$ commutes, so $\Psi_{R(X)}$ being a bijection forces $\Phi_X$ to be a bijection for every $X \in \mathcal{C}$.
14. We now construct the right adjoint $R : \mathcal{C} \to \operatorname{Fun}(B, \mathcal{C})$ directly.
15. Given an object $X \in \mathcal{C}$ and an object $b \in B$, form the $S(b)$-indexed product object $R(X)(b) := \prod_{v \in S(b)} X$ in $\mathcal{C}$ with projection morphisms $\pi_{b, v} : R(X)(b) \to X$ for $v \in \operatorname{Hom}_B(b, b_0)$ (where the empty product when $S(b) = \emptyset$ is the terminal object of $\mathcal{C}$).
16. For each morphism $u : b \to b'$ in $B$, define $R(X)(u) : R(X)(b) \to R(X)(b')$ as the unique morphism into the product $R(X)(b')$ whose $w$-th projection ($w \in S(b')$) is $\pi_{b', w} \circ R(X)(u) := \pi_{b, w \circ u} : R(X)(b) \to X$.
17. For $u = \mathrm{id}_b$, we have $\pi_{b, w} \circ R(X)(\mathrm{id}_b) = \pi_{b, w \circ \mathrm{id}_b} = \pi_{b, w}$ for all $w \in S(b)$, so $R(X)(\mathrm{id}_b) = \mathrm{id}_{R(X)(b)}$ by uniqueness of morphisms into a product.
18. For composable morphisms $u : b \to b'$ and $u' : b' \to b''$ in $B$ and any $w \in S(b'')$, we have $\pi_{b'', w} \circ R(X)(u') \circ R(X)(u) = \pi_{b', w \circ u'} \circ R(X)(u) = \pi_{b, w \circ u' \circ u} = \pi_{b'', w} \circ R(X)(u' \circ u)$, hence $R(X)(u' \circ u) = R(X)(u') \circ R(X)(u)$.
19. Thus $R(X) : B \to \mathcal{C}$ is a well-defined functor in $\operatorname{Fun}(B, \mathcal{C})$.
20. For any morphism $g : X \to Y$ in $\mathcal{C}$ and each $b \in B$, define $R(g)_b : R(X)(b) \to R(Y)(b)$ by $\pi_{b, v}^Y \circ R(g)_b := g \circ \pi_{b, v}^X$ for all $v \in S(b)$.
21. For $u : b \to b'$ in $B$ and $w \in S(b')$, we check $\pi_{b', w}^Y \circ R(Y)(u) \circ R(g)_b = \pi_{b, w \circ u}^Y \circ R(g)_b = g \circ \pi_{b, w \circ u}^X = g \circ \pi_{b', w}^X \circ R(X)(u) = \pi_{b', w}^Y \circ R(g)_{b'} \circ R(X)(u)$, so $R(g) : R(X) \to R(Y)$ is a natural transformation, and functoriality $R(g' \circ g) = R(g') \circ R(g)$ and $R(\mathrm{id}_X) = \mathrm{id}_{R(X)}$ follows immediately from the product projections.
22. Next define the map $\alpha_{H, X} : \operatorname{Hom}_{\mathcal{C}}(H(b_0), X) \to \operatorname{Nat}(H, R(X))$ for $H \in \operatorname{Fun}(B, \mathcal{C})$ and $X \in \mathcal{C}$ as follows: given $\psi : H(b_0) \to X$, for each $b \in B$ let $\alpha_{H, X}(\psi)_b : H(b) \to R(X)(b)$ be the unique morphism with $\pi_{b, v} \circ \alpha_{H, X}(\psi)_b := \psi \circ H(v)$ for every $v \in S(b)$.
23. To check naturality of $\alpha_{H, X}(\psi)$ along $u : b \to b'$ in $B$, compute for every $w \in S(b')$: $\pi_{b', w} \circ R(X)(u) \circ \alpha_{H, X}(\psi)_b = \pi_{b, w \circ u} \circ \alpha_{H, X}(\psi)_b = \psi \circ H(w \circ u) = \psi \circ H(w) \circ H(u) = \pi_{b', w} \circ \alpha_{H, X}(\psi)_{b'} \circ H(u)$.
24. By the universal property of the product $R(X)(b')$, we obtain $R(X)(u) \circ \alpha_{H, X}(\psi)_b = \alpha_{H, X}(\psi)_{b'} \circ H(u)$, so $\alpha_{H, X}(\psi) \in \operatorname{Nat}(H, R(X))$.
25. In the reverse direction, define $\beta_{H, X} : \operatorname{Nat}(H, R(X)) \to \operatorname{Hom}_{\mathcal{C}}(H(b_0), X)$ by $\beta_{H, X}(\eta) := \pi_{b_0, \mathrm{id}_{b_0}} \circ \eta_{b_0}$.
26. For any $\psi : H(b_0) \to X$, we have $\beta_{H, X}(\alpha_{H, X}(\psi)) = \pi_{b_0, \mathrm{id}_{b_0}} \circ \alpha_{H, X}(\psi)_{b_0} = \psi \circ H(\mathrm{id}_{b_0}) = \psi$.
27. Conversely, let $\eta \in \operatorname{Nat}(H, R(X))$, and set $\psi := \beta_{H, X}(\eta) = \pi_{b_0, \mathrm{id}_{b_0}} \circ \eta_{b_0}$. Fix any $b \in B$ and any $v \in S(b) = \operatorname{Hom}_B(b, b_0)$.
28. By naturality of $\eta$ along $v : b \to b_0$, we have $\eta_{b_0} \circ H(v) = R(X)(v) \circ \eta_b$.
29. Post-composing with $\pi_{b_0, \mathrm{id}_{b_0}}$ gives $\psi \circ H(v) = \pi_{b_0, \mathrm{id}_{b_0}} \circ R(X)(v) \circ \eta_b = \pi_{b, \mathrm{id}_{b_0} \circ v} \circ \eta_b = \pi_{b, v} \circ \eta_b$.
30. Comparing with the defining property of $\alpha_{H, X}(\psi)_b$ in step 22, both $\alpha_{H, X}(\psi)_b$ and $\eta_b$ have identical projections onto every factor $v \in S(b)$, so $\alpha_{H, X}(\psi)_b = \eta_b$ for all $b \in B$, hence $\alpha_{H, X}(\beta_{H, X}(\eta)) = \eta$.
31. Thus $\alpha_{H, X}$ is a bijection with inverse $\beta_{H, X}$.
32. To verify naturality of $\beta$ (hence $\alpha$) in $H$, let $\gamma : H' \to H$ be a natural transformation and $\eta : H \to R(X)$; then $\beta_{H', X}(\eta \circ \gamma) = \pi_{b_0, \mathrm{id}_{b_0}} \circ \eta_{b_0} \circ \gamma_{b_0} = \beta_{H, X}(\eta) \circ \gamma_{b_0}$.
33. To verify naturality of $\beta$ in $X$, let $g : X \to Y$ in $\mathcal{C}$; then $\beta_{H, Y}(R(g) \circ \eta) = \pi_{b_0, \mathrm{id}_{b_0}}^Y \circ R(g)_{b_0} \circ \eta_{b_0} = g \circ \pi_{b_0, \mathrm{id}_{b_0}}^X \circ \eta_{b_0} = g \circ \beta_{H, X}(\eta)$.
34. Therefore $R$ is a right adjoint to $\operatorname{ev}_{b_0}$.
35. Applying steps 8-13 shows that $\Phi_X : \operatorname{Hom}_{\mathcal{C}}(L(b_0), X) \to \operatorname{Cocone}(\operatorname{ev}_{b_0} \circ F, X)$ is a bijection for every $X \in \mathcal{C}$.
36. Consequently $(L(b_0), (\lambda_{k, b_0})_{k \in K})$ is a colimit of $\operatorname{ev}_{b_0} \circ F$ in $\mathcal{C}$.
37. Since $b_0 \in B$ was arbitrary, $(L, \lambda)$ is a levelwise colimit of $F$.
38. Combining this with `levelwise-colimit-implies-global` shows that global and levelwise colimits coincide in $\operatorname{Fun}(B, \mathcal{C})$ for every locally small category $\mathcal{C}$.
