+++
title = "Truncated higher derivations and ideal-preserving integrability in positive characteristic"
kind = "definition"
+++

## Statement

Let $k$ be a field of prime characteristic $p > 0$ and let $A := k[w_1, \dots, w_n]$ be the polynomial ring in $n \ge 1$ indeterminates over $k$.
For an integer $m \ge 1$, a **length-$m$ higher $k$-derivation** on $A$ is a tuple $G = (G_0, G_1, \dots, G_m)$ of $k$-linear maps $G_r : A \to A$ such that $G_0 = \mathrm{id}_A$ and the generalized product rule
$$G_r(ab) = \sum_{u+v=r} G_u(a) G_v(b)$$
holds for all $a, b \in A$ and all $0 \le r \le m$.
Equivalently, $G$ corresponds bijectively to the $k$-algebra homomorphism $\Psi_G : A \to A[t]/(t^{m+1})$ defined by $\Psi_G(a) := \sum_{r=0}^m G_r(a) t^r \pmod{t^{m+1}}$ satisfying $\Psi_G(a) \equiv a \pmod{t}$.
Given an ideal $L \subseteq A$:
- A $k$-derivation $\theta \in \operatorname{Der}_k(A)$ is **$L$-preserving** if $\theta(L) \subseteq L$; write $\operatorname{Der}_k(L)$ for the $A$-module of $L$-preserving $k$-derivations.
- A length-$m$ higher $k$-derivation $G$ is **$L$-preserving** if $G_r(L) \subseteq L$ for every $0 \le r \le m$ (equivalently $\Psi_G(L) \subseteq L \cdot A[t]/(t^{m+1})$).
- A derivation $\theta \in \operatorname{Der}_k(L)$ is **$L$-preservingly $m$-integrable** if there exists an $L$-preserving length-$m$ higher $k$-derivation $G = (G_0, \dots, G_m)$ with $G_1 = \theta$. Write $\operatorname{Ider}_k(L; m) \subseteq \operatorname{Der}_k(L)$ for the set of $L$-preservingly $m$-integrable derivations.
For any finite generating family $f_1, \dots, f_s \in A$ of $L = (f_1, \dots, f_s)$, define the **first-order differential ideal** $M_1(L) := \big(\frac{\partial f_\ell}{\partial w_i} : 1 \le \ell \le s,\; 1 \le i \le n\big) \subseteq A$.
