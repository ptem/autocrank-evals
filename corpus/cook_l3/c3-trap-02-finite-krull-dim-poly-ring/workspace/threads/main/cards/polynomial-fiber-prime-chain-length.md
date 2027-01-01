+++
title = "At most two comparable primes of R[x] contract to the same prime of R"
kind = "claim"
+++

## Statement

Let $R$ be a commutative ring with $1$, and let $\mathfrak{p}$ be a prime ideal of $R$. If $P_0 \subsetneq P_1 \subsetneq \dots \subsetneq P_k$ is a strictly increasing chain of prime ideals of $R[x]$ satisfying $P_i \cap R = \mathfrak{p}$ for every $0 \le i \le k$, then $k \le 1$ (so at most two comparable primes of $R[x]$ lie over $\mathfrak{p}$).

## Proof

1. Replacing $R$ by the integral domain $D := R / \mathfrak{p}$ and $P_i$ by $P_i / \mathfrak{p} R[x]$, we reduce to a strict chain of prime ideals $Q_0 \subsetneq Q_1 \subsetneq \dots \subsetneq Q_k$ in $D[x]$ with $Q_i \cap D = (0)$ for all $i$.
2. Localizing $D[x]$ at the multiplicative set $S := D \setminus \{0\}$ yields $S^{-1} D[x] = K[x]$, where $K := \operatorname{Frac}(D)$ is a field.
3. Because every $Q_i$ is disjoint from $S$, the localized ideals $S^{-1} Q_0 \subsetneq S^{-1} Q_1 \subsetneq \dots \subsetneq S^{-1} Q_k$ form a strictly increasing chain of prime ideals in the principal ideal domain $K[x]$.
4. Every nonzero prime ideal of $K[x]$ is maximal, so any strict chain of prime ideals in $K[x]$ has length at most $1$, forcing $k \le 1$.
