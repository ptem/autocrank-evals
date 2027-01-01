+++
title = "Prime-Product Containment"
kind = "claim"
deps = []
+++

## Statement
In a commutative ring $R$ with ascending chain condition on ideals, every nonzero ideal $\mathfrak{a} \subseteq R$ contains a finite product $\mathfrak{p}_1 \cdots \mathfrak{p}_r$ of nonzero prime ideals ($r \ge 0$, empty product $= R$).

## Proof
If counterexamples exist, pick a maximal one $\mathfrak{a}$; then $\mathfrak{a} \neq R$ is not prime, so there exist $x, y \notin \mathfrak{a}$ with $xy \in \mathfrak{a}$, and $(\mathfrak{a} + (x))(\mathfrak{a} + (y)) \subseteq \mathfrak{a}$ gives a contradiction.
