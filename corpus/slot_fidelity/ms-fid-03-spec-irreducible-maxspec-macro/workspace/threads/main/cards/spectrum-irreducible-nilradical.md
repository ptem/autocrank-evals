+++
title = "Irreducibility of the Spectrum"
kind = "claim"
deps = []
conventions = ["prime_spec"]
+++

## Statement
Let $R$ be a commutative ring with $1$.
Then $\Spec(R)$ is an irreducible topological space if and only if the nilradical $\sqrt{(0)}$ of $R$ is a prime ideal.

## Proof
If $\sqrt{(0)}$ is prime, every nonempty basic open set $D(f)$ ($f \notin \sqrt{(0)}$) contains $\sqrt{(0)}$, so any two nonempty open sets intersect. Conversely, if $fg \in \sqrt{(0)}$, then $\Spec(R) = V(f) \cup V(g)$, so irreducibility forces $f \in \sqrt{(0)}$ or $g \in \sqrt{(0)}$.
