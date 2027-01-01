+++
title = "Solvability of x^2 - d y^2 = -1 when d has no prime factor 3 mod 4"
kind = "claim"

[[checks]]
id = "check-negative-unit-small"
kind = "falsification"
path = "checks/check-negative-unit-small.py"
desc = "Verify solvability of x^2 - d y^2 = -1 for all admissible d <= 30 and primes p = 1 mod 4 up to 400"
+++

## Statement

Let $d > 1$ be a square-free positive integer (meaning no square of a prime divides $d$) such that every prime divisor $p$ of $d$ satisfies $p = 2$ or $p \equiv 1 \pmod{4}$. Then the Diophantine equation $x^2 - d y^2 = -1$ has a solution in integers $x, y \in \mathbb{Z}$.

## Proof
