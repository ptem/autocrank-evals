+++
title = "Divisibility of the common-zero count of low-degree polynomial systems over finite fields"
kind = "claim"
+++

## Statement

Let $\mathbb{F}_q$ be a finite field of characteristic $p$ ($q = p^r$, $r \ge 1$), let $n \ge 1$ and $m \ge 0$ be integers, and let $f_1, \dots, f_m \in \mathbb{F}_q[x_1, \dots, x_n]$ satisfy $f_j(0, \dots, 0) = 0$ and have total degrees $d_j \ge 0$ (taking $d_j = 0$ for the zero polynomial) with $\sum_{j=1}^m d_j < n$.
Let $Z = \{a \in \mathbb{F}_q^n : f_1(a) = \dots = f_m(a) = 0\}$. Then $p \mid |Z|$, and in particular $Z$ contains a nonzero vector.

## Proof

If $m = 0$, then $Z = \mathbb{F}_q^n$ has cardinality $q^n = p^{rn}$, divisible by $p$ and at least $2$. Assume $m \ge 1$.
We first show $\sum_{u \in \mathbb{F}_q} u^k = 0$ in $\mathbb{F}_q$ for every integer $0 \le k < q - 1$ (with $0^0 := 1$). For $k = 0$ the sum is $q \cdot 1_{\mathbb{F}_q} = 0$; for $1 \le k < q - 1$, $t^k - 1$ has at most $k < q - 1$ roots in $\mathbb{F}_q^\times$, so pick $c \in \mathbb{F}_q^\times$ with $c^k \neq 1$. Permuting by $u \mapsto cu$ yields $c^k \sum_u u^k = \sum_u u^k$, forcing $\sum_u u^k = 0$.
Define $P(x_1, \dots, x_n) = \prod_{j=1}^m (1 - f_j(x_1, \dots, x_n)^{q - 1}) \in \mathbb{F}_q[x_1, \dots, x_n]$.
For every $u \in \mathbb{F}_q$, Lagrange's theorem on $\mathbb{F}_q^\times$ gives $u^{q-1} = 1$ for $u \neq 0$ and $0^{q-1} = 0$ (since $q - 1 \ge 1$). Hence $P(a) = 1$ if $a \in Z$ and $P(a) = 0$ if $a \notin Z$, giving $|Z| \cdot 1_{\mathbb{F}_q} = \sum_{a \in \mathbb{F}_q^n} P(a)$.
Because $\deg(P) \le (q - 1)\sum_{j=1}^m d_j < n(q - 1)$, every monomial $x_1^{k_1} \cdots x_n^{k_n}$ appearing in $P$ has $k_1 + \dots + k_n < n(q - 1)$, so some index $i$ satisfies $0 \le k_i < q - 1$.
For every such monomial, $\sum_{a \in \mathbb{F}_q^n} a_1^{k_1} \cdots a_n^{k_n} = \prod_{s=1}^n (\sum_{u \in \mathbb{F}_q} u^{k_s}) = 0$ because the $i$-th factor vanishes.
By linearity, $|Z| \cdot 1_{\mathbb{F}_q} = 0$ in $\mathbb{F}_q$, so $p \mid |Z|$. Since $\mathbf{0} \in Z$, $|Z| \ge 1$, which with $p \mid |Z|$ implies $|Z| \ge p \ge 2$.
