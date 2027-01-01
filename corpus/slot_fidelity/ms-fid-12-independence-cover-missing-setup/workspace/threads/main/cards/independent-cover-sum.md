+++
title = "Complementarity of Independent Sets and Vertex Covers"
kind = "claim"
deps = []
+++

## Statement
For every finite simple graph $G = (V, E)$, the maximum cardinality of an independent set in $G$
plus the minimum cardinality of a vertex cover of $G$ equals $|V|$.

## Proof
A subset $I \subseteq V$ is independent if and only if $V \setminus I$ meets every edge of $G$ (is a vertex cover), so maximizing $|I|$ is equivalent to minimizing $|V \setminus I| = |V| - |I|$.
