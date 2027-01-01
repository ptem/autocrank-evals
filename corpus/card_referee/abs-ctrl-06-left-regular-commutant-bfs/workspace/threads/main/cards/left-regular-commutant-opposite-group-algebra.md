+++
title = "Commutant of the left regular representation equals right translations and opposite group algebra"
kind = "claim"
sources = ["ref-rep#group-algebra-ops", "ref-aux#bg-algebra", "ref-aux#character-remarks"]
conventions = ["reg_left"]
+++

## Statement

Let $G$ be a finite group with complex group algebra $\mathbb{C}[G] = \bigoplus_{x \in G} \mathbb{C} e_x$ (with multiplication $e_x e_y = e_{x y}$), equipped with the left regular representation $\lambda$ pinned by convention `reg_left`. Let $\rho(h) \in \operatorname{End}_{\mathbb{C}}(\mathbb{C}[G])$ be the right translation operator $\rho(h) e_x := e_{x h^{-1}}$ from `ref-rep#group-algebra-ops`. Then the commutant $\mathcal{E} := \{T \in \operatorname{End}_{\mathbb{C}}(\mathbb{C}[G]) : T \lambda(g) = \lambda(g) T \text{ for all } g \in G\}$ equals $\operatorname{span}_{\mathbb{C}}\{\rho(h) : h \in G\}$, and the evaluation map $\Phi : \mathcal{E} \to \mathbb{C}[G]^{\mathrm{op}}$, $\Phi(T) := T(e_1)$, is an isomorphism of unital $\mathbb{C}$-algebras.

## Proof

1. First verify $\operatorname{span}_{\mathbb{C}}\{\rho(h) : h \in G\} \subseteq \mathcal{E}$. For any $g, h, x \in G$, associativity of multiplication in $G$ gives
   $$\rho(h)(\lambda(g) e_x) = \rho(h) e_{g x} = e_{(g x) h^{-1}} = e_{g (x h^{-1})} = \lambda(g) e_{x h^{-1}} = \lambda(g)(\rho(h) e_x).$$
   Since $\{e_x : x \in G\}$ is a $\mathbb{C}$-basis of $\mathbb{C}[G]$, each $\rho(h)$ commutes with every $\lambda(g)$, and hence every $\mathbb{C}$-linear combination of $\{\rho(h)\}$ lies in $\mathcal{E}$.
2. Conversely, take any $T \in \mathcal{E}$, and expand $T(e_1) = \sum_{u \in G} c_u e_u$ with $c_u \in \mathbb{C}$. For every basis element $e_x$ ($x \in G$), we have $e_x = \lambda(x) e_1$ by convention `reg_left`, so $T \in \mathcal{E}$ yields
   $$T(e_x) = T(\lambda(x) e_1) = \lambda(x) T(e_1) = \sum_{u \in G} c_u \lambda(x) e_u = \sum_{u \in G} c_u e_{x u} = \sum_{h \in G} c_{h^{-1}} e_{x h^{-1}} = \left(\sum_{h \in G} c_{h^{-1}} \rho(h)\right)(e_x),$$
   where the reindexing $h = u^{-1}$ is a bijection on $G$. Hence $T = \sum_{h \in G} c_{h^{-1}} \rho(h) \in \operatorname{span}_{\mathbb{C}}\{\rho(h) : h \in G\}$, proving $\mathcal{E} = \operatorname{span}_{\mathbb{C}}\{\rho(h) : h \in G\}$.
3. We now verify that $\Phi : \mathcal{E} \to \mathbb{C}[G]^{\mathrm{op}}$, $\Phi(T) = T(e_1)$, is a unital $\mathbb{C}$-algebra isomorphism (using the opposite multiplication $a \cdot_{\mathrm{op}} b := b a$ from Definition 1.1 of `ref-rep#group-algebra-ops`). Clearly $\Phi$ is $\mathbb{C}$-linear and $\Phi(\mathrm{id}) = e_1 = 1_{\mathbb{C}[G]^{\mathrm{op}}}$.
4. Injectivity of $\Phi$: if $\Phi(T) = T(e_1) = 0$, then Step 2 gives $T(e_x) = \lambda(x) T(e_1) = 0$ for every $x \in G$, so $T = 0$.
5. Surjectivity of $\Phi$: given any $a = \sum_{u \in G} c_u e_u \in \mathbb{C}[G]$, Step 1 shows $T_a := \sum_{h \in G} c_{h^{-1}} \rho(h) \in \mathcal{E}$, and $\Phi(T_a) = T_a(e_1) = \sum_{h \in G} c_{h^{-1}} e_{h^{-1}} = \sum_{u \in G} c_u e_u = a$.
6. Multiplicativity of $\Phi$: for any $S, T \in \mathcal{E}$, write $T(e_1) = \sum_{u \in G} c_u e_u$ and $S(e_1) = \sum_{v \in G} d_v e_v$. Using $e_u = \lambda(u) e_1$ and $S \in \mathcal{E}$,
   $$\Phi(S \circ T) = S(T(e_1)) = \sum_{u \in G} c_u S(\lambda(u) e_1) = \sum_{u \in G} c_u \lambda(u) S(e_1) = \sum_{u, v \in G} c_u d_v e_{u v} = T(e_1) S(e_1) = \Phi(S) \cdot_{\mathrm{op}} \Phi(T).$$
   Thus $\Phi$ is an isomorphism of unital $\mathbb{C}$-algebras.
