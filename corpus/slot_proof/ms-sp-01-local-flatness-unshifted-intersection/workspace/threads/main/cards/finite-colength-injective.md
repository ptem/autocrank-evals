+++
title = "Injectivity on Finite-Colength Ideals"
kind = "claim"
deps = []
+++

## Statement
Let $(R, \mathfrak{m})$ be a commutative Noetherian local ring and $M$ an $R$-module satisfying $\operatorname{Tor}_1^R(R/\mathfrak{m}, M) = 0$. Then for every ideal $J \subseteq R$ containing a power $\mathfrak{m}^n$, the natural map $J \otimes_R M \to M$ is injective.

## Proof
Since $R/J$ has finite length, induction on length using short exact sequences $0 \to R/\mathfrak{m} \to R/J' \to R/J'' \to 0$ gives $\operatorname{Tor}_1^R(R/J, M) = 0$, hence $J \otimes_R M \to M$ is injective.
