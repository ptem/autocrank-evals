+++
title = "Bracket Identities Under the Section 1 Sign Convention"
kind = "claim"
deps = []
+++

## Statement
Under the Section~1 conventions $\iota_{X_H}\omega = -dH$ and $\{F, G\} := \omega(X_F, X_G)$, for all smooth functions $F, G \in C^\infty(M)$ we have $\{F, G\} = X_F(G) = -X_G(F)$ and $X_{\{F, G\}} = [X_F, X_G]$.

## Proof
By definition, $\{F, G\} = \omega(X_F, X_G) = (\iota_{X_F}\omega)(X_G) = -dF(X_G) = -X_G(F)$. By skew-symmetry of $\omega$, $\omega(X_F, X_G) = -\omega(X_G, X_F) = -(\iota_{X_G}\omega)(X_F) = +dG(X_F) = X_F(G)$. Since $d\omega = 0$ and $\mathcal{L}_{X_H}\omega = d(\iota_{X_H}\omega) + \iota_{X_H}(d\omega) = d(-dH) = 0$, the commutator formula $\iota_{[X_F, X_G]}\omega = \mathcal{L}_{X_F}(\iota_{X_G}\omega) - \iota_{X_G}(\mathcal{L}_{X_F}\omega) = \mathcal{L}_{X_F}(-dG) = -d(X_F(G)) = -d\{F, G\}$ implies $X_{\{F, G\}} = [X_F, X_G]$ by nondegeneracy of $\omega$.
