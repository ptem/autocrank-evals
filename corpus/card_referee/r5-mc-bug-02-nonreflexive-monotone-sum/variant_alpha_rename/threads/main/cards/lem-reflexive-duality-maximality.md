+++
title = "Convex representation criterion for maximal monotonicity in reflexive Banach spaces"
kind = "claim"
deps = ["def-monotone-representing-duality"]
+++

## Statement

Let $E$ be a **reflexive** real Banach space ($E = E^{**}$) and let $T : E \rightrightarrows E^*$ be a monotone operator. If there exists a proper convex function $\psi : E \times E^* \to (-\infty, +\infty]$ whose conjugate $\psi^* : E^* \times E \to (-\infty, +\infty]$ is proper and satisfies $\psi(x, x^*) \ge \langle x, x^* \rangle$, $\psi^*(x^*, x) \ge \langle x, x^* \rangle$ for all $(x, x^*) \in E \times E^*$, and $\{(x, x^*) \in E \times E^* : \psi^*(x^*, x) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(T)$, then $T$ is maximally monotone (equivalently $T + J$ is surjective onto $E^*$).
