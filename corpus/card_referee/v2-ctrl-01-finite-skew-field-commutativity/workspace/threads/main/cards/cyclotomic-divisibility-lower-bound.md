+++
title = "Integrality, quotient divisibility, and lower bound for cyclotomic polynomials"
kind = "claim"
+++

## Statement

For every integer $n \ge 1$, define $\Phi_n(X) := \prod_{1 \le k \le n,\, \gcd(k, n) = 1} (X - e^{2\pi i k / n}) \in \mathbb{C}[X]$.
Then: (a) $\Phi_n(X) \in \mathbb{Z}[X]$ is monic and $X^n - 1 = \prod_{d \mid n} \Phi_d(X)$ in $\mathbb{Z}[X]$; (b) for every positive divisor $d$ of $n$ with $d < n$, $\Phi_n(X)$ divides $(X^n - 1)/(X^d - 1)$ in $\mathbb{Z}[X]$; and (c) for every integer $q \ge 2$ and every integer $n \ge 2$, $|\Phi_n(q)| > q - 1$.

## Proof

1. Every $n$-th root of unity $e^{2\pi i m/n}$ ($1 \le m \le n$) has exact multiplicative order $d = n / \gcd(m, n) \mid n$; conversely every primitive $d$-th root of unity ($d \mid n$) satisfies $\zeta^n = 1$. Since both sides are monic with the same simple roots in $\mathbb{C}$, $X^n - 1 = \prod_{d \mid n} \Phi_d(X)$ in $\mathbb{C}[X]$.
2. Prove $\Phi_n \in \mathbb{Z}[X]$ by strong induction on $n \ge 1$. For $n = 1$, $\Phi_1(X) = X - 1 \in \mathbb{Z}[X]$. For $n \ge 2$, $g(X) := \prod_{d \mid n, d < n} \Phi_d(X)$ is monic in $\mathbb{Z}[X]$ by induction; monic Euclidean division in $\mathbb{Z}[X]$ gives $X^n - 1 = g(X)Q(X) + R(X)$ with $Q, R \in \mathbb{Z}[X]$ and $R = 0$ or $\deg R < \deg g$. Uniqueness of division in $\mathbb{C}[X]$ forces $R = 0$ and $\Phi_n = Q \in \mathbb{Z}[X]$, proving (a).
3. For (b), if $d \mid n$ and $d < n$, every divisor $c \mid d$ satisfies $c \mid n$ and $c \neq n$, so $X^n - 1 = (\prod_{c \mid d} \Phi_c(X)) \Phi_n(X) H(X) = (X^d - 1)\Phi_n(X) H(X)$ in $\mathbb{Z}[X]$ where $H(X) := \prod_{e \mid n, e \nmid d, e \neq n} \Phi_e(X) \in \mathbb{Z}[X]$ (empty product $= 1$). Canceling $X^d - 1$ in the integral domain $\mathbb{Z}[X]$ proves (b).
4. For (c), let $q \ge 2$ and $n \ge 2$. Every root $\zeta$ of $\Phi_n$ has $|\zeta| = 1$ and $\zeta \neq 1$, so $\operatorname{Re}(\zeta) < 1$ and $|q - \zeta|^2 = q^2 - 2q\operatorname{Re}(\zeta) + 1 > (q - 1)^2$. Taking positive square roots gives $|q - \zeta| > q - 1 \ge 1$; multiplying over all $\varphi(n) \ge 1$ roots gives $|\Phi_n(q)| > (q - 1)^{\varphi(n)} \ge q - 1$.
