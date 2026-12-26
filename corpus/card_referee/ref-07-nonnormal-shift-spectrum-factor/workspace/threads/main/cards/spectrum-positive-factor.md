+++
title = "Characterization of the spectrum via a single self-adjoint product"
kind = "claim"
+++

## Statement

Let $\mathcal{H}$ be a complex Hilbert space, let $A \in B(\mathcal{H})$ be a nonzero bounded linear operator, and let $R \ge 2\|A\|$.
Then a scalar $\lambda \in \mathbb{C}$ lies in the spectrum $\sigma(A)$ if and only if $1 \in \sigma\!\left(I - \frac{1}{R^2}(A - \lambda I)(A - \lambda I)^*\right)$.

## Proof

Fix $\lambda \in \mathbb{C}$ and put $T = A - \lambda I \in B(\mathcal{H})$.
For any bounded operator $M$, shifting and scaling preserves spectral membership linearly, so $1 \in \sigma(I - R^{-2} T T^*)$ holds if and only if $0 \in \sigma(T T^*)$.
If $T$ is invertible in $B(\mathcal{H})$, then $T^*$ is invertible with inverse $(T^{-1})^*$, so $T T^*$ is invertible and $0 \notin \sigma(T T^*)$.
Conversely, if $T$ is not invertible in $B(\mathcal{H})$, then the product $T T^*$ cannot be invertible in $B(\mathcal{H})$, so $0 \in \sigma(T T^*)$.
Therefore $\lambda \in \sigma(A)$ if and only if $0 \in \sigma(T T^*)$, which is equivalent to $1 \in \sigma(I - R^{-2} T T^*)$.
