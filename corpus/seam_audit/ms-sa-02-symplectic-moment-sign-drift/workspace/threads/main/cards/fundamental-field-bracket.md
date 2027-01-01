+++
title = "Bracket of Fundamental Action Vector Fields"
kind = "claim"
deps = []
+++

## Statement
For a smooth left action $\Phi : G \times M \to M$ of a Lie group $G$ on $M$ with fundamental vector fields $\xi_M(p) := \left.\frac{d}{dt}\right|_{t=0} \exp(t\xi) \cdot p$ ($\xi \in \mathfrak{g}$), we have $[\xi_M, \eta_M] = -[\xi, \eta]_M$ for all $\xi, \eta \in \mathfrak{g}$.

## Proof
For $g \in G$ and $\eta \in \mathfrak{g}$, the pushforward satisfies $(\Phi_g)_* \eta_M = (\operatorname{Ad}_g \eta)_M$ because $\Phi_g(\exp(s\eta)\cdot p) = \exp(s \operatorname{Ad}_g \eta) \cdot \Phi_g(p)$. Setting $g = \exp(-t\xi)$ and differentiating at $t = 0$ gives $[\xi_M, \eta_M] = \left.\frac{d}{dt}\right|_{t=0} (\Phi_{\exp(-t\xi)})_* \eta_M = \left.\frac{d}{dt}\right|_{t=0} (\operatorname{Ad}_{\exp(-t\xi)} \eta)_M = (-[\xi, \eta])_M = -[\xi, \eta]_M$.
