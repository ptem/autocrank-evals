+++
title = "Variational characterization of the L^q norm over arbitrary measure spaces"
kind = "claim"
+++

## Statement

Let $(X, \mathcal{M}, \mu)$ be an arbitrary positive measure space and let $1 \le p, q \le \infty$ satisfy $p^{-1} + q^{-1} = 1$.
Then for every measurable function $g \in L^q(\mu)$,
$$\|g\|_q = \sup\left\{\left|\int_X f g\,d\mu\right| : f \in L^p(\mu),\; \|f\|_p = 1\right\}.$$

## Proof

By Holder's inequality, $|\int_X f g\,d\mu| \le \|f\|_p \|g\|_q = \|g\|_q$ for every $f \in L^p(\mu)$ with $\|f\|_p = 1$, so the supremum is at most $\|g\|_q$.
If $\|g\|_q = 0$, the reverse inequality holds since the supremum is nonnegative. Assume $\|g\|_q > 0$.
When $1 < q < \infty$, define $f = |g|^{q-1} \overline{\operatorname{sgn}(g)} / \|g\|_q^{q-1}$; then $\|f\|_p = 1$ and $\int_X f g\,d\mu = \|g\|_q$.
When $q = 1$ ($p = \infty$), take $f = \overline{\operatorname{sgn}(g)}$ on $\{g \neq 0\}$ and $0$ elsewhere; then $\|f\|_\infty = 1$ and $\int_X f g\,d\mu = \|g\|_1$.
When $q = \infty$ ($p = 1$), fix any $0 < \varepsilon < \|g\|_\infty$ and set $E = \{x \in X : |g(x)| > \|g\|_\infty - \varepsilon\}$.
By definition of the essential supremum, $\mu(E) > 0$, so we may choose a measurable subset $F \subseteq E$ with $0 < \mu(F) < \infty$.
Defining $f = \mu(F)^{-1} \overline{\operatorname{sgn}(g)} \mathbf{1}_F$ gives $\|f\|_1 = 1$ and $\int_X f g\,d\mu = \mu(F)^{-1} \int_F |g|\,d\mu \ge \|g\|_\infty - \varepsilon$.
Letting $\varepsilon \to 0$ yields equality for all $1 \le q \le \infty$.
