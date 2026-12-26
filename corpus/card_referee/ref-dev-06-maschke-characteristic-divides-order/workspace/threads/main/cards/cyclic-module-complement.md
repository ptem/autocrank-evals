+++
title = "Complete reducibility of finite-dimensional modules over finite cyclic groups"
kind = "claim"
sources = ["ref_rep#complete-reducibility"]
+++

## Statement

Let $G$ be a finite cyclic group, let $k$ be any field, and let $V$ be a finite-dimensional $k[G]$-module.
Then for every $k[G]$-submodule $W \subseteq V$, there exists a $k[G]$-submodule $W' \subseteq V$ such that $V = W \oplus W'$.

## Proof

Choose a $k$-linear projection $\pi : V \to W$ with $\pi(w) = w$ for all $w \in W$.
Form the group-averaged operator $\tilde{\pi}(v) = \frac{1}{|G|} \sum_{g \in G} g \cdot \pi(g^{-1} \cdot v)$ on $V$.
Since $G$ is finite and $V$ is a finite-dimensional $k[G]$-module, the invariant complement theorem (`ref_rep#complete-reducibility`) applies directly.
Setting $W' = \ker(\tilde{\pi})$ yields a $k[G]$-invariant complement satisfying $V = W \oplus W'$.
