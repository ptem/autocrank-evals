+++
title = "Truncated higher derivations and ideal-preserving integrability in positive characteristic"
kind = "definition"
+++

## Statement

Let $k$ be a field of prime characteristic $p > 0$ and let $R := k[x_1, \dots, x_n]$ be the polynomial ring in $n \ge 1$ indeterminates over $k$.
For an integer $m \ge 1$, a **length-$m$ higher $k$-derivation** on $R$ is a tuple $D = (D_0, D_1, \dots, D_m)$ of $k$-linear maps $D_r : R \to R$ such that $D_0 = \mathrm{id}_R$ and the generalized product rule
$$D_r(ab) = \sum_{u+v=r} D_u(a) D_v(b)$$
holds for all $a, b \in R$ and all $0 \le r \le m$.
Equivalently, $D$ corresponds bijectively to the $k$-algebra homomorphism $\Phi_D : R \to R[t]/(t^{m+1})$ defined by $\Phi_D(a) := \sum_{r=0}^m D_r(a) t^r \pmod{t^{m+1}}$ satisfying $\Phi_D(a) \equiv a \pmod{t}$.
Given an ideal $I \subseteq R$:
- A $k$-derivation $\delta \in \operatorname{Der}_k(R)$ is **$I$-preserving** if $\delta(I) \subseteq I$; write $\operatorname{Der}_k(I)$ for the $R$-module of $I$-preserving $k$-derivations.
- A length-$m$ higher $k$-derivation $D$ is **$I$-preserving** if $D_r(I) \subseteq I$ for every $0 \le r \le m$ (equivalently $\Phi_D(I) \subseteq I \cdot R[t]/(t^{m+1})$).
- A derivation $\delta \in \operatorname{Der}_k(I)$ is **$I$-preservingly $m$-integrable** if there exists an $I$-preserving length-$m$ higher $k$-derivation $D = (D_0, \dots, D_m)$ with $D_1 = \delta$. Write $\operatorname{Ider}_k(I; m) \subseteq \operatorname{Der}_k(I)$ for the set of $I$-preservingly $m$-integrable derivations.
For any finite generating family $f_1, \dots, f_s \in R$ of $I = (f_1, \dots, f_s)$, define the **first-order differential ideal** $J_1(I) := \big(\frac{\partial f_\ell}{\partial x_i} : 1 \le \ell \le s,\; 1 \le i \le n\big) \subseteq R$.
