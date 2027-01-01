+++
title = "Invertibility of All Nonzero Ideals"
kind = "claim"
deps = ["main/integrality-determinant", "main/ideal-contains-prime-product", "main/maximal-inverse-strict"]
+++

## Statement
Let $R$ be an integrally closed integral domain with the ascending chain condition on ideals in which every nonzero prime ideal is maximal, and let $K$ be its fraction field. For every nonzero ideal $\mathfrak{a} \subseteq R$, define $\mathfrak{a}^{-1} := \{x \in K : x\mathfrak{a} \subseteq R\}$. Then $\mathfrak{a}\mathfrak{a}^{-1} = R$.

## Proof
First establish prime-product containment and $\mathfrak{p}^{-1} \supsetneq R$ for every nonzero prime $\mathfrak{p}$. By integrality, $\mathfrak{p}\mathfrak{p}^{-1} = \mathfrak{p}$ is impossible, so maximality forces $\mathfrak{p}\mathfrak{p}^{-1} = R$. If non-invertible nonzero ideals exist, pick a maximal one $\mathfrak{a}$ and a maximal ideal $\mathfrak{p} \supseteq \mathfrak{a}$; then $\mathfrak{a} \subsetneq \mathfrak{a}\mathfrak{p}^{-1} \subseteq R$ by integrality, so $\mathfrak{a}\mathfrak{p}^{-1}$ is invertible, hence so is $\mathfrak{a}$.
