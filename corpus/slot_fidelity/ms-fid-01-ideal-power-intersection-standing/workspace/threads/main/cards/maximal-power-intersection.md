+++
title = "Vanishing of Maximal Ideal Power Intersection"
kind = "claim"
deps = []
+++

## Statement
Let $(R, \mathfrak{m})$ be a commutative Noetherian local ring with unique maximal ideal $\mathfrak{m}$,
and let $M$ be a finitely generated $R$-module.
Then $\bigcap_{n=1}^{\infty} \mathfrak{m}^n M = 0$.

## Proof
Set $N := \bigcap_{n \ge 1} \mathfrak{m}^n M$. Since $R$ is Noetherian and $M$ is finitely generated, $N$ is finitely generated and satisfies $\mathfrak{m} N = N$ by the uniform-shift lemma; local elimination then forces $N = 0$.
