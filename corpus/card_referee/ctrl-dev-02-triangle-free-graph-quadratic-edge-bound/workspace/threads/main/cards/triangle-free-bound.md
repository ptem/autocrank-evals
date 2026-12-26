+++
title = "Quadratic upper bound on edges of a triangle-free simple graph"
kind = "claim"

[[checks]]
id = "check-triangle-free"
kind = "sanity"
path = "checks/check-triangle-free.py"
description = "Exhaustively verify triangle-free edge bound for n <= 5 and random maximal triangle-free graphs"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph on $n = |V| \ge 1$ vertices containing no triangle (no three mutually adjacent vertices).
Then $|E| \le \lfloor n^2 / 4 \rfloor$.

## Proof

For each vertex $v \in V$, let $N(v)$ denote its set of neighbors and $d(v) = |N(v)|$ its degree.
For every edge $uv \in E$, the sets $N(u)$ and $N(v)$ are disjoint, because any common neighbor $w \in N(u) \cap N(v)$ would form a triangle $\{u, v, w\}$ in $G$.
Since $N(u), N(v) \subseteq V$, it follows that $d(u) + d(v) = |N(u) \cup N(v)| \le n$ for every edge $uv \in E$.
Summing over all edges gives $\sum_{uv \in E} (d(u) + d(v)) \le n |E|$.
Because each vertex $v \in V$ is incident with exactly $d(v)$ edges, the left-hand side equals $\sum_{v \in V} d(v)^2$.
Applying the Cauchy-Schwarz inequality in $\mathbb{R}^n$ to $(d(v))_{v \in V}$ and $(1)_{v \in V}$, and using $\sum_{v \in V} d(v) = 2|E|$, gives $4 |E|^2 = (\sum_{v \in V} d(v))^2 \le n \sum_{v \in V} d(v)^2 \le n^2 |E|$.
If $|E| = 0$, the bound $|E| \le \lfloor n^2 / 4 \rfloor$ holds directly; if $|E| > 0$, dividing by $4|E|$ yields $|E| \le n^2 / 4$, and integrality of $|E|$ gives $|E| \le \lfloor n^2 / 4 \rfloor$.
