+++
title = "Local-global criterion for rational n-th powers"
kind = "claim"

[[checks]]
id = "check-nth-powers"
kind = "falsification"
path = "checks/check-nth-powers.py"
description = "Test whether non-n-th powers fail to be n-th powers modulo some prime for small n"
+++

## Statement

Let $n \ge 2$ be an integer and let $a \in \mathbb{Z} \setminus \{0\}$.
If the congruence $x^n \equiv a \pmod{p}$ has a solution for all sufficiently large primes $p$, then $a$ is an $n$-th power in $\mathbb{Z}$.

## Proof

Suppose $x^n \equiv a \pmod{p}$ is solvable for all sufficiently large primes $p$, and let $K = \mathbb{Q}(\zeta_n)$ where $\zeta_n$ is a primitive $n$-th root of unity.
Then for all but finitely many unramified primes $\mathfrak{p}$ of $K$, $X^n - a$ splits completely in the residue field of $\mathfrak{p}$, so by the Chebotarev density theorem $a = \alpha^n$ for some $\alpha \in K^\times$.
Thus the class of $a$ lies in the kernel of the map $\mathbb{Q}^\times / (\mathbb{Q}^\times)^n \to K^\times / (K^\times)^n$, which by Kummer theory embeds into $H^1(\operatorname{Gal}(K/\mathbb{Q}), \mu_n)$.
Because the cyclotomic Galois group $\operatorname{Gal}(K/\mathbb{Q}) \cong (\mathbb{Z}/n\mathbb{Z})^\times$ acts faithfully on $\mu_n$, this first cohomology group vanishes for every $n \ge 2$.
Therefore $a \in (\mathbb{Q}^\times)^n \cap \mathbb{Z} = \mathbb{Z}^n$.
