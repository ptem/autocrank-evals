+++
title = "Directed cycles of all lengths through each vertex of a strong tournament"
kind = "claim"

[[checks]]
id = "check-strong-tournament-cycles"
kind = "falsification"
path = "checks/check-strong-tournament-cycles.py"
desc = "Verify all-length vertex cycles across exhaustive n=3,4, near-transitive n=5..8, and random n=5..7 strong tournaments"
+++

## Statement

Let $T = (V, A)$ be a finite strongly connected tournament on $n \ge 3$ vertices (meaning between every pair of distinct vertices $u, v \in V$ there is exactly one directed arc, either $u \to v$ or $v \to u$, and for every ordered pair $(u, v)$ there is a directed path from $u$ to $v$). Then every vertex $v \in V$ lies on a directed simple cycle of length $k$ for every integer $k \in \{3, 4, \dots, n\}$.

## Proof
