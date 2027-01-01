+++
title = "Finite Subgroups of Multiplicative Units"
kind = "claim"
deps = ["main/poly-root-bound", "main/totient-order-count"]
+++

## Statement
Let $K$ be a field and let $G \le K^\times$ be a finite subgroup of its multiplicative group. Then $G$ is cyclic.

## Proof
Let $n = |G|$. For each divisor $d \mid n$, every element $g \in G$ with $g^d = 1$ is a root of $x^d - 1 \in K[x]$. Since $K$ is a field (hence a commutative integral domain), $x^d - 1$ has at most $d$ roots in $K$, hence at most $d$ solutions in $G$. Applying the order-count criterion implies that $G$ is cyclic.
