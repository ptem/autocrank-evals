+++
title = "Direct Image Along Quasi-Compact Quasi-Separated Morphisms"
kind = "claim"
deps = []
+++

## Statement
Let $f : X \to Y$ be a quasi-compact and quasi-separated morphism of schemes, and let $\mathcal{F}$ be a quasi-coherent $\mathcal{O}_X$-module. Then the direct image $f_* \mathcal{F}$ is a quasi-coherent $\mathcal{O}_Y$-module.

## Proof
The question is local on $Y$, so we may assume $Y = \operatorname{Spec} A$ is affine. Since $f$ is quasi-compact, $X = f^{-1}(Y)$ is covered by finitely many affine open subschemes $U_1, \dots, U_r$. Because $f$ is quasi-separated, each intersection $U_i \cap U_j$ is quasi-compact and therefore covered by finitely many affine open subschemes $V_{ijk}$ ($1 \le k \le m_{ij}$). For every $a \in A$, the sheaf condition on the cover $\{U_i\}$ yields an exact sequence
\[
0 \to \Gamma(X, \mathcal{F}) \to \prod_{i=1}^r \Gamma(U_i, \mathcal{F}) \rightrightarrows \prod_{i,j,k} \Gamma(V_{ijk}, \mathcal{F})
\]
and an analogous exact sequence over $f^{-1}(D(a))$ with each open set replaced by its intersection with $f^{-1}(D(a))$. Since each $U_i$ and $V_{ijk}$ is affine and $\mathcal{F}$ is quasi-coherent, we have $\Gamma(U_i \cap f^{-1}(D(a)), \mathcal{F}) \cong \Gamma(U_i, \mathcal{F})_a$ and similarly on $V_{ijk}$. Because localization at $a$ is exact and commutes with \emph{finite} products, tensoring the global exact sequence with $A_a$ produces an isomorphism $\Gamma(X, \mathcal{F})_a \xrightarrow{\sim} \Gamma(f^{-1}(D(a)), \mathcal{F}) = \Gamma(D(a), f_* \mathcal{F})$ for every $a \in A$. Thus $f_* \mathcal{F} \cong \widetilde{\Gamma(X, \mathcal{F})}$ is quasi-coherent.
