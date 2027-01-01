+++
title = "First variation and weak harmonicity of an affine energy minimizer"
kind = "claim"
deps = ["disk-weak-energy-def"]
+++

## Statement

Let $u_0 \in H^1(D)$, and suppose $u \in \mathcal{A}_{u_0}$ satisfies $E(u) \le E(w)$ for all $w \in \mathcal{A}_{u_0}$.
Then $\iint_D \nabla u \cdot \nabla \varphi \, dx = 0$ for every $\varphi \in H^1_0(D)$, and $u$ is the unique minimizer of $E$ in $\mathcal{A}_{u_0}$ (modulo null sets).

## Proof

1. Fix any test function $\varphi \in H^1_0(D)$. Since $u - u_0 \in H^1_0(D)$ and $H^1_0(D)$ is a linear subspace of $H^1(D)$, we have $u + t\varphi = u_0 + ((u - u_0) + t\varphi) \in \mathcal{A}_{u_0}$ for every $t \in \mathbb{R}$.
2. Because $\nabla u, \nabla \varphi \in L^2(D; \mathbb{R}^2)$, Cauchy-Schwarz yields $\nabla u \cdot \nabla \varphi \in L^1(D)$.
3. Expanding $|\nabla(u + t\varphi)|^2 = |\nabla u|^2 + 2t \nabla u \cdot \nabla \varphi + t^2 |\nabla \varphi|^2$ and integrating over $D$ gives $J(t) := E(u + t\varphi) = E(u) + 2t \iint_D \nabla u \cdot \nabla \varphi \, dx + t^2 E(\varphi)$.
4. Since $J(t) \ge J(0)$ for all $t \in \mathbb{R}$ and $J$ is a finite quadratic polynomial, $0 = J'(0) = 2 \iint_D \nabla u \cdot \nabla \varphi \, dx$.
5. Conversely, suppose $w \in \mathcal{A}_{u_0}$ is any other minimizer of $E$, and set $\psi := w - u = (w - u_0) - (u - u_0) \in H^1_0(D)$.
6. Expanding $E(w) = E(u + \psi) = E(u) + 2 \iint_D \nabla u \cdot \nabla \psi \, dx + E(\psi)$ and applying step 4 to $\varphi = \psi$ gives $E(w) = E(u) + E(\psi)$.
7. Since $E(w) = E(u)$, we obtain $E(\psi) = \iint_D |\nabla \psi|^2 \, dx = 0$, hence $\nabla \psi = 0$ almost everywhere in $D$.
8. Choose a sequence $(\psi_n)_{n \ge 1}$ in $C_c^\infty(D)$ converging to $\psi$ in $H^1(D)$. For each $n$ and every $(x_1, x_2) \in D$, extending $\psi_n$ by $0$ outside $D$ gives $\psi_n(x_1, x_2) = \int_{-1}^{x_1} \partial_1 \psi_n(t, x_2) \, dt$.
9. By Cauchy-Schwarz, $|\psi_n(x_1, x_2)|^2 \le (x_1 + 1) \int_{-1}^{1} |\partial_1 \psi_n(t, x_2)|^2 \, dt \le 2 \int_{-1}^{1} |\partial_1 \psi_n(t, x_2)|^2 \, dt$; integrating over $x_1 \in (-1, 1)$ and $x_2 \in (-1, 1)$ yields $\|\psi_n\|_{L^2(D)}^2 \le 4 E(\psi_n)$.
10. Letting $n \to \infty$ gives $\|\psi\|_{L^2(D)}^2 \le 4 E(\psi) = 0$, so $\psi = 0$ almost everywhere in $D$, proving $w = u$ in $H^1(D)$.
