+++
title = "Representation of primes congruent to 1 mod 4 as sums of two squares"
kind = "claim"

[[checks]]
id = "check-two-squares"
kind = "sanity"
path = "checks/check-two-squares.py"
description = "Brute-force verify the piecewise involution f, its unique fixed point, and g-fixed points for p = 1 mod 4 up to 500"
+++

## Statement

Let $p$ be a prime number with $p \equiv 1 \pmod{4}$.
Then there exist positive integers $a$ and $b$ such that $p = a^2 + b^2$.

## Proof

Let $S = \{(x, y, z) \in \mathbb{Z}_{>0}^3 : x^2 + 4yz = p\}$; since $1 \le x < \sqrt{p}$ and $1 \le y, z < p/4$, $S$ is finite.
No triple in $S$ satisfies $x = y - z$ (else $p = (y + z)^2$, impossible for prime $p$) or $x = 2y$ (else $4 \mid p$). Since $y - z < 2y$, $S$ partitions disjointly into $S_1 = \{x < y - z\}$, $S_2 = \{y - z < x < 2y\}$, and $S_3 = \{x > 2y\}$.
Define $f : S \to S$ by $f(x,y,z) = (x + 2z, z, y - x - z)$ on $S_1$, $(2y - x, y, x - y + z)$ on $S_2$, and $(x - 2y, x - y + z, y)$ on $S_3$.
Direct expansion verifies that each branch preserves $x^2 + 4yz = p$ and positivity of all three coordinates, while sending $S_1 \to S_3$, $S_3 \to S_1$, and $S_2 \to S_2$.
Composing $f$ with itself yields the identity on each of $S_1$, $S_2$, and $S_3$, so $f$ is an involution on $S$.
Since $f$ swaps $S_1$ and $S_3$, every fixed point lies in $S_2$ and satisfies $2y - x = x$, i.e., $x = y$, giving $x(x + 4z) = p$. Primality of $p$ forces the unique fixed point $(1, 1, (p-1)/4) \in S_2$.
Because non-fixed points of an involution pair up, $|S| \equiv |\operatorname{Fix}(f)| = 1 \pmod{2}$, so $|S|$ is odd.
The involution $g(x, y, z) = (x, z, y)$ on $S$ therefore satisfies $|\operatorname{Fix}(g)| \equiv |S| \equiv 1 \pmod{2}$, giving a fixed point $(x, y, y) \in S$; setting $a = x$ and $b = 2y$ yields $p = a^2 + b^2$.
