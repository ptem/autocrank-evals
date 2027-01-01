+++
title = "Boundary Domination on a Horizontal Strip"
kind = "claim"
deps = ["main/rectangle-max-modulus", "main/cosh-strip-damping"]
+++

## Statement
Let $f$ be continuous on the closed strip $\overline{S}_{\pi/2} = \{z \in \mathbb{C} : |\operatorname{Im} z| \le \pi/2\}$ and holomorphic on its interior $S_{\pi/2}$. Suppose $|f(z)| \le M$ on $\partial S_{\pi/2}$ and there exist $A, B > 0$ and $\alpha \in (0, 1)$ such that $|f(z)| \le A \exp(B e^{\alpha |\operatorname{Re} z|})$ on $\overline{S}_{\pi/2}$. Then $|f(z)| \le M$ throughout $\overline{S}_{\pi/2}$.

## Proof
Choose $\beta \in (\alpha, 1)$ and for $\varepsilon > 0$ set $f_\varepsilon(z) := f(z) \exp(-\varepsilon \cosh(\beta z))$. By the unit-angle damping bound, $\operatorname{Re}\cosh(\beta z) \ge \delta \cosh(\beta x) \ge (\delta/2) e^{\beta |x|}$ with $\delta = \cos(\beta\pi/2) > 0$. Hence $|f_\varepsilon(z)| \le M$ on $\partial S_{\pi/2}$ and $|f_\varepsilon(\pm R + iy)| \to 0$ uniformly in $|y| \le \pi/2$ as $R \to \infty$. Applying maximum modulus on $[-R, R] \times [-\pi/2, \pi/2]$, sending $R \to \infty$, and then $\varepsilon \downarrow 0$ yields $|f(z)| \le M$.
