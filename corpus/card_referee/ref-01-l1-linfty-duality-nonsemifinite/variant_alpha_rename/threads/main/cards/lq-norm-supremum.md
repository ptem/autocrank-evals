+++
title = "Variational characterization of the L^q norm over arbitrary measure spaces"
kind = "claim"
+++

## Statement

Let $(\Omega, \Sigma, \nu)$ be an arbitrary positive measure space and let $1 \le \alpha, \beta \le \infty$ satisfy $\alpha^{-1} + \beta^{-1} = 1$.
Then for every measurable function $\psi \in L^\beta(\nu)$,
$$\|\psi\|_\beta = \sup\left\{\left|\int_\Omega \phi \psi\,d\nu\right| : \phi \in L^\alpha(\nu),\; \|\phi\|_\alpha = 1\right\}.$$

## Proof

By Holder's inequality, $|\int_\Omega \phi \psi\,d\nu| \le \|\phi\|_\alpha \|\psi\|_\beta = \|\psi\|_\beta$ for every $\phi \in L^\alpha(\nu)$ with $\|\phi\|_\alpha = 1$, so the supremum is at most $\|\psi\|_\beta$.
If $\|\psi\|_\beta = 0$, the reverse inequality holds since the supremum is nonnegative. Assume $\|\psi\|_\beta > 0$.
When $1 < \beta < \infty$, define $\phi = |\psi|^{\beta-1} \overline{\operatorname{sgn}(\psi)} / \|\psi\|_\beta^{\beta-1}$; then $\|\phi\|_\alpha = 1$ and $\int_\Omega \phi \psi\,d\nu = \|\psi\|_\beta$.
When $\beta = 1$ ($\alpha = \infty$), take $\phi = \overline{\operatorname{sgn}(\psi)}$ on $\{\psi \neq 0\}$ and $0$ elsewhere; then $\|\phi\|_\infty = 1$ and $\int_\Omega \phi \psi\,d\nu = \|\psi\|_1$.
When $\beta = \infty$ ($\alpha = 1$), fix any $0 < \eta < \|\psi\|_\infty$ and set $A = \{\omega \in \Omega : |\psi(\omega)| > \|\psi\|_\infty - \eta\}$.
By definition of the essential supremum, $\nu(A) > 0$, so we may choose a measurable subset $B \subseteq A$ with $0 < \nu(B) < \infty$.
Defining $\phi = \nu(B)^{-1} \overline{\operatorname{sgn}(\psi)} \mathbf{1}_B$ gives $\|\phi\|_1 = 1$ and $\int_\Omega \phi \psi\,d\nu = \nu(B)^{-1} \int_B |\psi|\,d\nu \ge \|\psi\|_\infty - \eta$.
Letting $\eta \to 0$ yields equality for all $1 \le \beta \le \infty$.
