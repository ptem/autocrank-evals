+++
title = "Uniform lead of 3-mod-4 primes over 1-mod-4 primes"
kind = "claim"
+++

## Statement

For every real number $x \ge 2$, let $\pi(x; 4, 1)$ denote the number of prime numbers $p \le x$ satisfying $p \equiv 1 \pmod 4$, and let $\pi(x; 4, 3)$ denote the number of prime numbers $p \le x$ satisfying $p \equiv 3 \pmod 4$. Then $\pi(x; 4, 3) \ge \pi(x; 4, 1)$ for all real $x \ge 2$.

## Proof

1. Let $\chi : \mathbb{Z} \to \{-1, 0, 1\}$ denote the non-principal character modulo $4$ ($\chi(n) = 1$ for $n \equiv 1 \pmod 4$, $\chi(n) = -1$ for $n \equiv 3 \pmod 4$, and $\chi(n) = 0$ for even $n$).
2. Define the prime-power weighted sum $\psi(x, \chi) := \sum_{n \le x} \chi(n) \Lambda(n)$, where $\Lambda(n) = \log p$ if $n = p^k$ ($k \ge 1$) and $0$ otherwise.
3. Splitting $\psi(x, \chi)$ by prime powers $p^k$ ($k \ge 1$) gives $\psi(x, \chi) = \sum_{p \le x} \chi(p) \log p + \sum_{p^2 \le x} \chi(p^2) \log p + \sum_{k \ge 3} \sum_{p^k \le x} \chi(p^k) \log p$.
4. Notice that for every odd prime $p$, $p^2 \equiv 1 \pmod 4$, so $\chi(p^2) = +1$ for ALL odd primes $p$; thus the prime-square contribution is strictly positive and equals $\sum_{3 \le p \le \sqrt{x}} \log p \sim \sqrt{x}$.
5. On the other hand, the explicit analytic formula for $L(s, \chi)$ expresses $\psi(x, \chi) = -\sum_{\rho} \frac{x^\rho}{\rho} + O(\log x)$, where the sum runs over the nontrivial zeros $\rho = \frac{1}{2} + i \gamma$ of $L(s, \chi)$ and oscillates symmetrically around $0$ with mean $0$ on the $\sqrt{x}$ scale.
6. Subtracting the positive prime-square bias $\sum_{3 \le p \le \sqrt{x}} \log p \approx \sqrt{x}$ from step 3 gives $\sum_{p \le x} \chi(p) \log p = -\sum_{3 \le p \le \sqrt{x}} \log p + \psi(x, \chi) + O(x^{1/3})$, where the negative deterministic drift $-\sqrt{x}$ strictly outweighs the zero-mean oscillatory sum $-\sum_\rho x^\rho/\rho$ across all $x \ge 3$.
7. Applying partial summation to pass from $\sum_{p \le x} \chi(p) \log p \le 0$ to the unweighted prime counts yields $\pi(x; 4, 1) - \pi(x; 4, 3) \le 0$, i.e., $\pi(x; 4, 3) \ge \pi(x; 4, 1)$ for every real $x \ge 2$.
