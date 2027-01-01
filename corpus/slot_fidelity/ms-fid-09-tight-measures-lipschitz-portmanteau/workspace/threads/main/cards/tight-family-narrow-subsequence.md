+++
title = "Sequential Compactness of Tight Measure Families"
kind = "claim"
deps = []
+++

## Statement
Let $(S, d)$ be a complete separable metric space and let $\Pi$ be a tight family of Borel probability measures on $S$.
Then every sequence $(\mu_n)_{n \ge 1}$ in $\Pi$ has a subsequence $(\mu_{n_k})$ and a Borel probability measure $\mu$ on $S$ such that
$\int_S f\,d\mu_{n_k} \to \int_S f\,d\mu$ for every bounded continuous function $f : S \to \mathbb{R}$.

## Proof
Embed $S$ homeomorphically into $[0,1]^{\mathbb{N}}$, extract a narrowly convergent subsequence of compactly supported truncations by tightness, and identify the limit as a Borel probability measure on $S$.
