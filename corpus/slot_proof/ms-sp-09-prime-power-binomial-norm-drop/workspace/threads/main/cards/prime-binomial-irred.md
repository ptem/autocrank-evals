+++
title = "Prime-Degree Binomial Irreducibility"
kind = "claim"
deps = []
+++

## Statement
Let $E$ be a field, $p$ a prime, and $c \in E^\times$. Then $X^p - c$ is irreducible over $E$ if and only if $c \notin E^p$.

## Proof
If $c = b^p$ then $X - b$ divides $X^p - c$. Conversely, if $X^p - c = g(X)h(X)$ with $1 \le \deg g = d < p$, the constant term $(-1)^d g(0)$ of $g$ is a product of $d$ roots (each having $p$-th power $c$), so $((-1)^d g(0))^p = c^d$; since $\gcd(d, p) = 1$, $u d + v p = 1$ yields $c = (((-1)^d g(0))^u c^v)^p \in E^p$.
