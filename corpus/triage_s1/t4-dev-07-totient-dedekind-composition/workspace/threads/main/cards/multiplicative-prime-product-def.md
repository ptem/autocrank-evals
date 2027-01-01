+++
title = "Totient and prime-plus-one multiplicative functions"
kind = "definition"
+++

## Statement

For every integer $n \ge 1$, define the two multiplicative arithmetic functions
$$\varphi(n) := n \prod_{p \mid n} \left(1 - \frac{1}{p}\right), \qquad \psi(n) := n \prod_{p \mid n} \left(1 + \frac{1}{p}\right),$$
where each product runs over all distinct prime divisors $p$ of $n$ (with empty products equal to $1$, so $\varphi(1) = \psi(1) = 1$).
