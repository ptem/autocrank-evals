+++
title = "Direct Image From Countable Disjoint Unions of Affine Schemes"
kind = "claim"
deps = ["main/qcqs-pushforward-qcoh"]
+++

## Statement
Let $Y = \operatorname{Spec} A$ be an affine scheme, let $\{X_n = \operatorname{Spec} B_n\}_{n \ge 1}$ be a countable family of affine $Y$-schemes with structure morphisms $f_n : X_n \to Y$, and let $f : X := \coprod_{n=1}^{\infty} X_n \to Y$ be the induced morphism on their disjoint union. For any quasi-coherent $\mathcal{O}_X$-module $\mathcal{F}$, the direct image $f_* \mathcal{F}$ is quasi-coherent on $Y$ and isomorphic to $\widetilde{M}$, where $M := \prod_{n=1}^{\infty} \Gamma(X_n, \mathcal{F}|_{X_n})$.

## Proof
First verify that $f$ is separated (and hence quasi-separated): the diagonal $\Delta_{X/Y} : X \to X \times_Y X = \coprod_{m,n \ge 1} (X_m \times_Y X_n)$ maps each component $X_n$ via the diagonal $\Delta_{X_n/Y} : X_n \to X_n \times_Y X_n$, which is a closed immersion because $X_n$ and $Y$ are affine, and misses all cross-components $X_m \times_Y X_n$ ($m \neq n$), which are open and closed in $X \times_Y X$. Thus $\Delta_{X/Y}$ is a closed immersion, so $f$ is separated and therefore quasi-separated. Applying Theorem~\ref{theorem:qcqs-pushforward-qcoh} yields that $f_* \mathcal{F}$ is quasi-coherent on $Y = \operatorname{Spec} A$. Since $\Gamma(Y, f_* \mathcal{F}) = \Gamma(X, \mathcal{F}) = \prod_{n=1}^{\infty} \Gamma(X_n, \mathcal{F}|_{X_n}) = M$, we conclude $f_* \mathcal{F} \cong \widetilde{M}$.
