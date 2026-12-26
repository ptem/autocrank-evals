+++
title = "Base-p digit congruence for binomial coefficients modulo a prime"
kind = "claim"

[[checks]]
id = "check-base-p-binom"
kind = "sanity"
path = "checks/check-base-p-binom.py"
description = "Compare math.comb(m, n) mod p against base-p digit products across primes p <= 11"
+++

## Statement

Let $p$ be a prime and let $m, n \ge 0$ be integers with base-$p$ expansions $m = \sum_{i=0}^k m_i p^i$ and $n = \sum_{i=0}^k n_i p^i$, where $0 \le m_i, n_i \le p - 1$ for all $0 \le i \le k$.
Adopting the convention $\binom{a}{b} = 0$ whenever $b > a$, we have $\binom{m}{n} \equiv \prod_{i=0}^k \binom{m_i}{n_i} \pmod{p}$.

## Proof

Work in the polynomial ring $\mathbb{F}_p[X]$. For every $1 \le j \le p - 1$, $p$ divides $p! = j!(p-j)!\binom{p}{j}$ while $p \nmid j!(p-j)!$, so $\binom{p}{j} \equiv 0 \pmod{p}$ and $(1 + X)^p = 1 + X^p$ in $\mathbb{F}_p[X]$.
By induction on $i \ge 0$, $(1 + X)^{p^i} = 1 + X^{p^i}$ in $\mathbb{F}_p[X]$: $i = 0$ is immediate, and $(1 + X)^{p^{i+1}} = ((1 + X)^{p^i})^p = (1 + X^{p^i})^p = 1 + X^{p^{i+1}}$.
Therefore $(1 + X)^m = \prod_{i=0}^k ((1 + X)^{p^i})^{m_i} = \prod_{i=0}^k (1 + X^{p^i})^{m_i} = \prod_{i=0}^k \sum_{r_i=0}^{m_i} \binom{m_i}{r_i} X^{r_i p^i}$ in $\mathbb{F}_p[X]$.
Expanding the product expresses $(1 + X)^m$ as the sum over all tuples $(r_0, \dots, r_k)$ with $0 \le r_i \le m_i$ of $(\prod_{i=0}^k \binom{m_i}{r_i}) X^{\sum_{i=0}^k r_i p^i}$.
Because $0 \le r_i \le m_i \le p - 1$, uniqueness of base-$p$ representation ensures each exponent $\sum_{i=0}^k r_i p^i$ corresponds to at most one tuple $(r_0, \dots, r_k)$.
If $n_i \le m_i$ for every $i$, the unique tuple yielding exponent $n$ is $(n_0, \dots, n_k)$, so the coefficient of $X^n$ is $\prod_{i=0}^k \binom{m_i}{n_i} \bmod p$; if $n_i > m_i$ for some $i$, no tuple yields $n$, giving $0 = \prod_{i=0}^k \binom{m_i}{n_i} \bmod p$.
On the other hand, the binomial theorem gives the coefficient of $X^n$ in $(1 + X)^m$ as $\binom{m}{n} \bmod p$ (including $0$ when $n > m$). Equating coefficients of $X^n$ proves the congruence.
