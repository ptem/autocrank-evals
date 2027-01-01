+++
title = "Cyclic Criterion via Element Order Counts"
kind = "claim"
deps = []
+++

## Statement
Let $G$ be a finite group of order $n \ge 1$. If for every divisor $d \mid n$ there are at most $d$ elements $g \in G$ satisfying $g^d = 1$, then $G$ is cyclic.

## Proof
For each $d \mid n$, let $\psi(d)$ be the number of elements of exact order $d$. If $\psi(d) > 0$, pick $a$ of order $d$; its cyclic subgroup $\langle a \rangle$ already supplies $d$ solutions to $x^d = 1$, so every element of order $d$ lies in $\langle a \rangle$, whence $\psi(d) = \varphi(d)$. Thus $n = \sum_{d \mid n} \psi(d) \le \sum_{d \mid n} \varphi(d) = n$, forcing $\psi(d) = \varphi(d)$ for all $d \mid n$, in particular $\psi(n) = \varphi(n) \ge 1$.
