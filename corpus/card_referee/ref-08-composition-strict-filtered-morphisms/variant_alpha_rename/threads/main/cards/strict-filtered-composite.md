+++
title = "Closure of strict morphisms of filtered vector spaces under composition"
kind = "claim"
+++

## Statement

Let $\mathbb{K}$ be a field. A descending $\mathbb{Z}$-filtered vector space is a $\mathbb{K}$-vector space $U$ with subspaces $\cdots \supseteq G^{r-1} U \supseteq G^r U \supseteq G^{r+1} U \supseteq \cdots$.
A filtration-preserving $\mathbb{K}$-linear map $\psi : U \to W$ (meaning $\psi(G^r U) \subseteq G^r W$ for all $r \in \mathbb{Z}$) is called strict if $\psi(G^r U) = \psi(U) \cap G^r W$ for all $r \in \mathbb{Z}$.
If $\phi : X \to Y$ and $\theta : Y \to Z$ are strict morphisms of filtered $\mathbb{K}$-vector spaces, then $\theta \circ \phi : X \to Z$ is strict.

## Proof

Observe first that a filtration-preserving linear map $\psi : U \to W$ is strict if and only if $\psi^{-1}(G^r W) = G^r U + \ker(\psi)$ for all $r \in \mathbb{Z}$.
Indeed, if $\psi(G^r U) = \psi(U) \cap G^r W$ and $\psi(u) \in G^r W$, then $\psi(u) = \psi(u')$ for some $u' \in G^r U$, so $u = u' + (u - u') \in G^r U + \ker(\psi)$; the reverse inclusion is immediate.
Now fix $r \in \mathbb{Z}$. Since $\theta$ is strict, we have $\theta^{-1}(G^r Z) = G^r Y + \ker(\theta)$.
Taking preimages along $\phi$ gives $(\theta \circ \phi)^{-1}(G^r Z) = \phi^{-1}(G^r Y + \ker(\theta)) = \phi^{-1}(G^r Y) + \phi^{-1}(\ker(\theta))$.
Because $\phi$ is strict, $\phi^{-1}(G^r Y) = G^r X + \ker(\phi)$, and we have $\phi^{-1}(\ker(\theta)) = \ker(\theta \circ \phi) \supseteq \ker(\phi)$.
Hence $(\theta \circ \phi)^{-1}(G^r Z) = G^r X + \ker(\theta \circ \phi)$, proving that $\theta \circ \phi$ is strict.
