+++
title = "Equivalence of Closed Range for an Operator and Its Dual"
kind = "claim"
deps = ["main/open-mapping-inverse", "main/adjoint-ball-closure", "main/iterative-ball-lift"]
+++

## Statement
Let $X$ and $Y$ be complete normed spaces and let $T \in B(X, Y)$. Then $\operatorname{Ran}(T)$ is closed in $Y$ if and only if $\operatorname{Ran}(T^*)$ is closed in $X^*$.

## Proof
If $\operatorname{Ran}(T)$ is closed, $T : X \to \operatorname{Ran}(T)$ is a surjection between complete normed spaces, so $T(B_X) \supseteq c B_{\operatorname{Ran}(T)}$; if $x^* \in \overline{\operatorname{Ran}(T^*)}$, then $x^*$ vanishes on $\ker(T)$ and $|\langle x^*, x \rangle| \le c^{-1}\|x^*\|\|Tx\|$, so $y_0^*(Tx) := \langle x^*, x \rangle$ extends to $y^* \in Y^*$ with $T^* y^* = x^*$. Conversely, if $\operatorname{Ran}(T^*)$ is closed, the pre-annihilator ball inclusion gives $\overline{T(B_X)} \supseteq r B_Z$ for $Z = \overline{\operatorname{Ran}(T)}$, and iterative lifting yields $T(X) = Z$, so $\operatorname{Ran}(T)$ is closed.
