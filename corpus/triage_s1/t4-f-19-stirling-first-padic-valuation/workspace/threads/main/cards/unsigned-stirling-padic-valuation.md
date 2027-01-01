+++
title = "Exact p-adic valuation formula for unsigned Stirling numbers of the first kind"
kind = "claim"

[[checks]]
id = "check-stirling-padic"
kind = "falsification"
path = "checks/check-stirling-padic.py"
+++

## Statement

For integers $N \ge m \ge 0$, let $s(N, m)$ denote the unsigned Stirling number of the first kind, defined by the rising-factorial expansion $\prod_{j=0}^{N-1} (x + j) = \sum_{m=0}^N s(N, m) x^m$. Let $B_k$ denote the $k$-th Bernoulli number (defined by $\frac{t}{e^t - 1} = \sum_{k=0}^\infty B_k \frac{t^k}{k!}$, so $B_0 = 1, B_1 = -1/2, B_2 = 1/6, B_4 = -1/30, \dots$), and for a prime $p$ and nonzero rational $q$, let $v_p(q)$ denote the $p$-adic valuation of $q$. Then for every odd prime $p \ge 5$, every integer $n \ge 1$, every integer $a$ with $1 \le a \le p - 1$, and every even integer $k$ with $2 \le k \le p - 3$,
$$v_p\big(s(a p^n,\, a p^n - k)\big) = n + v_p(B_k).$$

## Proof
