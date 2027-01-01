+++
title = "Dimension equality and minimal-prime contraction for flat local maps with Artinian fiber"
kind = "claim"
sources = ["ref-ca#flat-fibers"]
+++

## Statement

Let $\varphi : (A, \mathfrak{m}_A) \to (B, \mathfrak{m}_B)$ be a flat local homomorphism of Noetherian local rings. Suppose the closed fiber $B / \mathfrak{m}_A B$ is an Artinian ring and $\dim(B) = d$. Then $\dim(A) = d$, and for every minimal prime ideal $\mathfrak{q}$ of $B$, the contraction $\mathfrak{p} := \varphi^{-1}(\mathfrak{q})$ is a minimal prime ideal of $A$.

## Proof

1. Because $\varphi$ is a local homomorphism, $\varphi(\mathfrak{m}_A) \subseteq \mathfrak{m}_B \subsetneq B$, so $\mathfrak{m}_A B \subseteq \mathfrak{m}_B$ and the closed fiber $F := B / \mathfrak{m}_A B$ is a nonzero ring.
2. Since $F$ is a nonzero Artinian ring, every prime ideal $\bar{\mathfrak{q}}$ of $F$ gives an Artinian integral domain $F / \bar{\mathfrak{q}}$ (which is a field, as descending chains $(x) \supseteq (x^2) \supseteq \dots$ for nonzero $x$ yield $x^k = x^{k+1} y$ and hence $x y = 1$). Thus every prime ideal of $F$ is maximal, so $\dim(B / \mathfrak{m}_A B) = 0$.
3. By Theorem 4.4(2) of `ref-ca#flat-fibers`, the flat local homomorphism $\varphi$ of Noetherian local rings satisfies $\dim(B) = \dim(A) + \dim(B / \mathfrak{m}_A B)$. Substituting $\dim(B) = d$ and $\dim(B / \mathfrak{m}_A B) = 0$ gives $\dim(A) = d$.
4. Now let $\mathfrak{q} \in \operatorname{Spec}(B)$ be a minimal prime of $B$, and set $\mathfrak{p} := \varphi^{-1}(\mathfrak{q}) \in \operatorname{Spec}(A)$. Suppose for contradiction that $\mathfrak{p}$ is not minimal in $A$; then there exists a prime ideal $\mathfrak{p}' \subsetneq \mathfrak{p}$ in $A$.
5. By Theorem 4.4(1) of `ref-ca#flat-fibers`, $\varphi$ satisfies going-down, so there exists a prime ideal $\mathfrak{q}' \in \operatorname{Spec}(B)$ with $\mathfrak{q}' \subseteq \mathfrak{q}$ and $\varphi^{-1}(\mathfrak{q}') = \mathfrak{p}'$.
6. Since $\varphi^{-1}(\mathfrak{q}') = \mathfrak{p}' \ne \mathfrak{p} = \varphi^{-1}(\mathfrak{q})$, we have $\mathfrak{q}' \ne \mathfrak{q}$ and therefore $\mathfrak{q}' \subsetneq \mathfrak{q}$, contradicting the minimality of $\mathfrak{q}$ in $B$. Hence $\mathfrak{p}$ is a minimal prime of $A$.
