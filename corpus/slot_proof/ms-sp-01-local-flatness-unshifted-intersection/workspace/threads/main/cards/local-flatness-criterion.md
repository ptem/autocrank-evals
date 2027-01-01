+++
title = "Local Tor Criterion for Flatness"
kind = "claim"
deps = ["main/local-adic-separated", "main/finite-colength-injective", "main/ideal-intersection-shift"]
+++

## Statement
Let $(R, \mathfrak{m}) \to (S, \mathfrak{n})$ be a local homomorphism of commutative Noetherian local rings and let $M$ be a finitely generated $S$-module. If $\operatorname{Tor}_1^R(R/\mathfrak{m}, M) = 0$, then $M$ is flat over $R$.

## Proof
It suffices to show that $K := \ker(I \otimes_R M \to M)$ vanishes for every ideal $I \subseteq R$. Fix $n \ge 1$ and set $J_n := I + \mathfrak{m}^n$. By finite-colength injectivity, $J_n \otimes_R M \to M$ is injective, so the composition $I \otimes_R M \to J_n \otimes_R M \to M$ has kernel $K = \ker(I \otimes_R M \to J_n \otimes_R M)$. Tensoring the short exact sequence $0 \to I \cap \mathfrak{m}^n \to I \oplus \mathfrak{m}^n \to J_n \to 0$ with $M$ shows that $K$ is contained in the image of $(I \cap \mathfrak{m}^n) \otimes_R M \to I \otimes_R M$. By the uniform-shift lemma, there exists $c \ge 0$ such that $I \cap \mathfrak{m}^n \subseteq \mathfrak{m}^{n-c} I$ for all $n \ge c$, hence $K \subseteq \mathfrak{m}^{n-c}(I \otimes_R M) \subseteq \mathfrak{n}^{n-c}(I \otimes_R M)$ for every $n \ge c$. Since $I$ is finitely generated over $R$ and $M$ is finitely generated over $S$, $I \otimes_R M$ is a finitely generated $S$-module, so maximal-adic separatedness forces $K = 0$.
