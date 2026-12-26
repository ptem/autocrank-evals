+++
title = "Characterization of the spectrum via a single self-adjoint product"
kind = "claim"
+++

## Statement

Let $\mathcal{K}$ be a complex Hilbert space, let $L \in B(\mathcal{K})$ be a nonzero bounded linear operator, and let $\rho \ge 2\|L\|$.
Then a scalar $\zeta \in \mathbb{C}$ lies in the spectrum $\sigma(L)$ if and only if $1 \in \sigma\!\left(I - \frac{1}{\rho^2}(L - \zeta I)(L - \zeta I)^*\right)$.

## Proof

Fix $\zeta \in \mathbb{C}$ and put $S = L - \zeta I \in B(\mathcal{K})$.
For any bounded operator $U$, shifting and scaling preserves spectral membership linearly, so $1 \in \sigma(I - \rho^{-2} S S^*)$ holds if and only if $0 \in \sigma(S S^*)$.
If $S$ is invertible in $B(\mathcal{K})$, then $S^*$ is invertible with inverse $(S^{-1})^*$, so $S S^*$ is invertible and $0 \notin \sigma(S S^*)$.
Conversely, if $S$ is not invertible in $B(\mathcal{K})$, then the product $S S^*$ cannot be invertible in $B(\mathcal{K})$, so $0 \in \sigma(S S^*)$.
Therefore $\zeta \in \sigma(L)$ if and only if $0 \in \sigma(S S^*)$, which is equivalent to $1 \in \sigma(I - \rho^{-2} S S^*)$.
