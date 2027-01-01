+++
title = "Log-convexity maximum bound for bounded holomorphic functions on a vertical strip"
kind = "lemma"
+++

## Statement

Let $S := \{z \in \mathbb{C} : 0 \le \operatorname{Re} z \le 1\}$ be the closed unit vertical strip with interior $S^\circ := \{z \in \mathbb{C} : 0 < \operatorname{Re} z < 1\}$. Let $F : S \to \mathbb{C}$ be continuous and bounded on $S$ and holomorphic on $S^\circ$. Suppose $M_0, M_1 > 0$ satisfy $|F(i y)| \le M_0$ and $|F(1 + i y)| \le M_1$ for all $y \in \mathbb{R}$. Then for every $\theta \in [0, 1]$ and $y \in \mathbb{R}$,
$$|F(\theta + i y)| \le M_0^{1 - \theta} M_1^\theta.$$

## Proof

1. Define the normalized function $G(z) := M_0^{z - 1} M_1^{-z} F(z) = \exp((z - 1)\log M_0 - z \log M_1) F(z)$ on $S$.
2. Because $M_0, M_1 > 0$, the exponential prefactor is entire and satisfies $|\exp((x + i y - 1)\log M_0 - (x + i y)\log M_1)| = M_0^{x - 1} M_1^{-x} \in [\min(M_0^{-1}, M_1^{-1}), \max(M_0^{-1}, M_1^{-1})]$ for all $x \in [0, 1]$ and $y \in \mathbb{R}$.
3. Thus $G$ is continuous and bounded on $S$ (say $|G(z)| \le B < \infty$ for all $z \in S$), holomorphic on $S^\circ$, and satisfies $|G(i y)| \le 1$ and $|G(1 + i y)| \le 1$ for all $y \in \mathbb{R}$.
4. It suffices to prove $|G(z)| \le 1$ for every $z \in S$, because multiplying by $M_0^{1 - \operatorname{Re} z} M_1^{\operatorname{Re} z}$ gives $|F(\theta + i y)| \le M_0^{1 - \theta} M_1^\theta$.
5. Fix an arbitrary $\varepsilon > 0$ and define the damped auxiliary function $G_\varepsilon(z) := G(z) e^{\varepsilon(z^2 - 1)}$ on $S$.
6. For $z = x + i y \in S$ ($0 \le x \le 1$), compute $\operatorname{Re}(z^2 - 1) = x^2 - y^2 - 1 \le 1 - y^2 - 1 = -y^2 \le 0$, so $|e^{\varepsilon(z^2 - 1)}| = e^{\varepsilon(x^2 - y^2 - 1)} \le e^{-\varepsilon y^2} \le 1$.
7. Hence $|G_\varepsilon(i y)| \le |G(i y)| \le 1$ and $|G_\varepsilon(1 + i y)| \le |G(1 + i y)| \le 1$ for all $y \in \mathbb{R}$, and $|G_\varepsilon(x + i y)| \le B e^{-\varepsilon y^2} \to 0$ uniformly in $x \in [0, 1]$ as $|y| \to \infty$.
8. Fix any point $z_0 = x_0 + i y_0 \in S$ and choose $R > |y_0|$ large enough that $B e^{-\varepsilon R^2} \le 1$.
9. On the boundary of the compact rectangle $Q_R := [0, 1] \times [-R, R]$, we have $|G_\varepsilon(z)| \le 1$ on both vertical sides (step 7) and on both horizontal sides $y = \pm R$ (since $|G_\varepsilon(x \pm i R)| \le B e^{-\varepsilon R^2} \le 1$).
10. Applying the maximum modulus principle to the holomorphic function $G_\varepsilon$ on $Q_R$ gives $|G_\varepsilon(z_0)| \le 1$, i.e., $|G(z_0)| \le e^{-\varepsilon \operatorname{Re}(z_0^2 - 1)}$.
11. Letting $\varepsilon \downarrow 0$ yields $|G(z_0)| \le 1$ for every $z_0 \in S$, completing the proof.
