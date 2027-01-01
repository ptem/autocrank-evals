+++
title = "Comparison isomorphism for quasi-coherent cohomology on separated schemes"
kind = "claim"
sources = ["ref-sh#affine-vanishing"]
+++

## Statement

Let $X$ be a separated scheme, let $\mathcal{U} = \{U_i\}_{i \in I}$ be an open affine cover of $X$, and let $\mathcal{F}$ be a quasi-coherent $\mathcal{O}_X$-module. Then for every integer $n \ge 0$, the canonical comparison map $\check{H}^n(\mathcal{U}, \mathcal{F}) \to H^n(X, \mathcal{F})$ from covering cohomology to derived-functor sheaf cohomology is an isomorphism.

## Proof

1. Fix an integer $q \ge 0$ and a $(q+1)$-tuple of indices $(i_0, \dots, i_q) \in I^{q+1}$, and write $U_{i_0 \dots i_q} := U_{i_0} \cap \dots \cap U_{i_q}$. We first prove by induction on $q \ge 0$ that $U_{i_0 \dots i_q}$ is an affine open subscheme of $X$.
2. For $q = 0$, $U_{i_0}$ is affine by assumption. For $q \ge 1$, set $W := U_{i_0 \dots i_{q-1}}$ (affine by the induction hypothesis) and $V := U_{i_q}$ (affine). Because $X$ is separated, the diagonal morphism $\Delta : X \to X \times_{\operatorname{Spec}\mathbb{Z}} X$ is a closed immersion. Pulling $\Delta$ back along the open immersion $W \times_{\operatorname{Spec}\mathbb{Z}} V \hookrightarrow X \times_{\operatorname{Spec}\mathbb{Z}} X$ identifies $W \cap V \cong (W \times_{\operatorname{Spec}\mathbb{Z}} V) \times_{X \times_{\operatorname{Spec}\mathbb{Z}} X} X$ with a closed subscheme of $W \times_{\operatorname{Spec}\mathbb{Z}} V$. Since a fiber product of affine schemes over $\operatorname{Spec}\mathbb{Z}$ is affine (corresponding to the tensor product of their global section rings over $\mathbb{Z}$) and every closed subscheme of an affine scheme is affine (corresponding to a quotient ring), $W \cap V = U_{i_0 \dots i_q}$ is affine.
3. Since $\mathcal{F}$ is quasi-coherent on $X$, its restriction $\mathcal{F}|_{U_{i_0 \dots i_q}}$ is quasi-coherent on the affine scheme $U_{i_0 \dots i_q}$. By Proposition 1.1 of `ref-sh#affine-vanishing`, we obtain $H^p(U_{i_0 \dots i_q}, \mathcal{F}) = 0$ for every integer $p > 0$.
4. Because every finite intersection $U_{i_0 \dots i_q}$ has vanishing higher sheaf cohomology with coefficients in $\mathcal{F}$, Theorem 2.1 of `ref-sh#thm-cover-acyclic` implies that the canonical map $\check{H}^n(\mathcal{U}, \mathcal{F}) \to H^n(X, \mathcal{F})$ is an isomorphism for every $n \ge 0$.
