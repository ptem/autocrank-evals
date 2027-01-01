+++
title = "First variation of the quadratic gradient energy and uniqueness of classical minimizers"
kind = "claim"
deps = ["disk-quadratic-energy-def"]
+++

## Statement

Let $g \in C(\partial D)$ and suppose $u \in \mathcal{A}_g$ satisfies $E(u) < \infty$ and $E(u) \le E(w)$ for all $w \in \mathcal{A}_g$.
Then $\Delta u = 0$ throughout $D$, and $u$ is the unique minimizer of $E$ in $\mathcal{A}_g$.

## Proof

1. Fix any test function $\varphi \in C_c^\infty(D)$, and let $K := \operatorname{supp}(\varphi) \subset D$ be its compact support.
2. For every $t \in \mathbb{R}$, the perturbed function $u + t\varphi$ lies in $C(\overline{D}) \cap C^2(D)$ and agrees with $u$ outside $K$, hence equals $g$ on $\partial D$, so $u + t\varphi \in \mathcal{A}_g$.
3. Because $|\nabla(u + t\varphi)|^2 = |\nabla u|^2 + 2t \nabla u \cdot \nabla \varphi + t^2 |\nabla \varphi|^2$, and both $|\nabla u|^2 \in L^1(D)$ and $|\nabla \varphi| \in L^\infty(D)$ with compact support $K$, Cauchy-Schwarz implies $\nabla u \cdot \nabla \varphi \in L^1(D)$.
4. Hence the scalar function $J(t) := E(u + t\varphi) = E(u) + 2t \iint_D \nabla u \cdot \nabla \varphi \, dx + t^2 \iint_D |\nabla \varphi|^2 \, dx$ is a finite quadratic polynomial in $t$ attaining its global minimum at $t = 0$.
5. Differentiating $J$ at $t = 0$ yields $0 = J'(0) = 2 \iint_D \nabla u \cdot \nabla \varphi \, dx$.
6. Choose $r \in (0, 1)$ large enough that $K \subset B_r(0) \subset \overline{B_r(0)} \subset D$. Since $u \in C^2(\overline{B_r(0)})$ and $\varphi$ vanishes in a neighborhood of $\partial B_r(0)$, integration by parts gives $\iint_{B_r(0)} \nabla u \cdot \nabla \varphi \, dx = -\iint_{B_r(0)} (\Delta u)\varphi \, dx$.
7. Thus $\iint_D (\Delta u)\varphi \, dx = 0$ for every $\varphi \in C_c^\infty(D)$. Since $\Delta u$ is continuous on $D$, the fundamental lemma of the calculus of variations yields $\Delta u = 0$ on $D$.
8. If $v \in \mathcal{A}_g$ is any other minimizer, then $\Delta v = 0$ on $D$ by the same argument, so $w := u - v \in C(\overline{D}) \cap C^2(D)$ is harmonic on $D$ with $w|_{\partial D} = 0$.
9. By the maximum and minimum principles for harmonic functions on the bounded domain $D$, $\max_{\overline{D}} w = \max_{\partial D} w = 0$ and $\min_{\overline{D}} w = \min_{\partial D} w = 0$, hence $u = v$ on $\overline{D}$.
