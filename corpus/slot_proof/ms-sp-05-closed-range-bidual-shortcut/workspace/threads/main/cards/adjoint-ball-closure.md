+++
title = "Pre-Annihilator Ball Inclusion From Closed Dual Range"
kind = "claim"
deps = []
+++

## Statement
Let $T \in B(X, Y)$ between complete normed spaces. If $\operatorname{Ran}(T^*)$ is closed in $X^*$, then there exists $r > 0$ such that $\overline{T(B_X)} \supseteq r B_Z$, where $Z := \overline{\operatorname{Ran}(T)}$.

## Proof
Factor $T$ through $Z$ so $T_0^* : Z^* \to X^*$ is injective with closed range $\operatorname{Ran}(T^*)$, giving $\|T_0^* z^*\| \ge r \|z^*\|$ for some $r > 0$; separating any $z \in r B_Z \setminus \overline{T(B_X)}$ by a functional $z^* \in Z^*$ yields a contradiction.
