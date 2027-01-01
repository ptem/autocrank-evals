+++
title = "Convex representation criterion for maximal monotonicity in reflexive Banach spaces"
kind = "claim"
deps = ["def-monotone-representing-duality"]
+++

## Statement

Let $X$ be a **reflexive** real Banach space ($X = X^{**}$) and let $T : X \rightrightarrows X^*$ be a monotone operator. If there exists a proper convex function $h : X \times X^* \to (-\infty, +\infty]$ whose conjugate $h^* : X^* \times X \to (-\infty, +\infty]$ is proper and satisfies $h(x, x^*) \ge \langle x, x^* \rangle$, $h^*(x^*, x) \ge \langle x, x^* \rangle$ for all $(x, x^*) \in X \times X^*$, and $\{(x, x^*) \in X \times X^* : h^*(x^*, x) = \langle x, x^* \rangle\} \subseteq \operatorname{gr}(T)$, then $T$ is maximally monotone (equivalently $T + J$ is surjective onto $X^*$).
