+++
title = "Divisibility of harmonic sum numerator by p^2 for primes p >= 5"
kind = "claim"

[[checks]]
id = "check-harmonic-p2"
kind = "sanity"
path = "checks/check-harmonic-p2.py"
description = "Check exact Fraction numerator divisibility by p^2 for primes 5 <= p <= 150"
+++

## Statement

Let $p \ge 5$ be a prime number, and write $\sum_{k=1}^{p-1} \frac{1}{k} = \frac{u}{v}$ with integers $u, v$ satisfying $v > 0$ and $\gcd(u, v) = 1$.
Then $p^2 \mid u$.

## Proof

Set $H = \sum_{k=1}^{p-1} \frac{1}{k} = \frac{u}{v}$ and $M = ((p - 1)!)^2$. Because $p$ is prime, $\gcd(p, (p - 1)!) = 1$ and hence $\gcd(p, M) = 1$.
Reindexing $k \mapsto p - k$ and averaging gives $2 H = \sum_{k=1}^{p-1} (\frac{1}{k} + \frac{1}{p - k}) = p \sum_{k=1}^{p-1} \frac{1}{k(p - k)}$.
Multiplying by $M$ yields $2 M H = p \sum_{k=1}^{p-1} t_k$, where each $t_k = \frac{M}{k(p - k)}$ is an integer since both $k$ and $p - k$ divide $(p - 1)!$.
For each $1 \le k \le p - 1$, let $k^{-1} \in \{1, \dots, p - 1\}$ be the multiplicative inverse of $k$ modulo $p$. From $t_k \cdot k(p - k) = M$ and $p - k \equiv -k \pmod{p}$, we obtain $-k^2 t_k \equiv M \pmod{p}$, so $t_k \equiv -M (k^{-1})^2 \pmod{p}$.
Because $k \mapsto k^{-1}$ permutes $\{1, \dots, p - 1\}$, summing gives $\sum_{k=1}^{p-1} t_k \equiv -M \sum_{m=1}^{p-1} m^2 = -M \frac{(p - 1)p(2p - 1)}{6} \pmod{p}$.
Since $p \ge 5$ is prime, $\gcd(p, 6) = 1$; because $6 \mid (p - 1)p(2p - 1)$, we have $6 \mid (p - 1)(2p - 1)$, so $\frac{(p - 1)p(2p - 1)}{6}$ is an integer divisible by $p$.
Hence $p \mid \sum_{k=1}^{p-1} t_k$, so $p^2 \mid 2 M H = \frac{2 M u}{v}$, which implies $p^2 \mid 2 M u$ (since $v \mid (p-1)! \mid M$). As $\gcd(p, 2M) = 1$, it follows that $p^2 \mid u$.
