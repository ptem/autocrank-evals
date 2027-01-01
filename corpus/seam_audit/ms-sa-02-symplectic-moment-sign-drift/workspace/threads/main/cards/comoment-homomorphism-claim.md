+++
title = "Bracket Preservation of the Comoment Map"
kind = "claim"
deps = ["main/bracket-derivation-identities", "main/fundamental-field-bracket"]
+++

## Statement
Let $\mu : M \to \mathfrak{g}^*$ be a smooth $G$-equivariant moment map for a symplectic left action of $G$ on $(M, \omega)$, meaning $\iota_{\xi_M}\omega = -d\mu^*(\xi)$ (so $X_{\mu^*(\xi)} = \xi_M$) and $\mu(g \cdot p) = \operatorname{Ad}^*_g(\mu(p))$ for all $g \in G, p \in M, \xi \in \mathfrak{g}$, where $\mu^*(\xi)(p) := \langle \mu(p), \xi \rangle$. Then $\mu^* : \mathfrak{g} \to C^\infty(M)$ is a Lie algebra homomorphism: $\{\mu^*(\xi), \mu^*(\eta)\} = \mu^*([\xi, \eta])$ for all $\xi, \eta \in \mathfrak{g}$.

## Proof
Fix $\xi, \eta \in \mathfrak{g}$ and $p \in M$. By $G$-equivariance, for every $t \in \mathbb{R}$ we have
\[
\mu^*(\eta)(\exp(t\xi) \cdot p) = \langle \operatorname{Ad}^*_{\exp(t\xi)}(\mu(p)), \eta \rangle = \langle \mu(p), \operatorname{Ad}_{\exp(-t\xi)}(\eta) \rangle.
\]
Differentiating at $t = 0$ gives $\xi_M(\mu^*(\eta))(p) = \langle \mu(p), -[\xi, \eta] \rangle = -\mu^*([\xi, \eta])(p)$. Since $X_{\mu^*(\xi)} = \xi_M$, the bracket evaluates to
\[
\{\mu^*(\xi), \mu^*(\eta)\} = -\xi_M(\mu^*(\eta)) = -\bigl(-\mu^*([\xi, \eta])\bigr) = \mu^*([\xi, \eta]).
\]
Hence $\mu^*$ is a Lie algebra homomorphism.
