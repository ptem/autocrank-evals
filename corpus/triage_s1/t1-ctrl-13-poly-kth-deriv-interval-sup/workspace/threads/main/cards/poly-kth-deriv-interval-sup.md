+++
title = "Sharp k-th derivative supremum bound for bounded polynomials on [-1, 1]"
kind = "claim"

[[checks]]
id = "check-poly-kth-deriv"
kind = "falsification"
path = "checks/check-poly-kth-deriv.py"
+++

## Statement

For all integers $n \ge 1$ and $k$ with $1 \le k \le n$, and every polynomial $P \in \mathbb{C}[x]$ of degree at most $n$,
$$\max_{x \in [-1, 1]} |P^{(k)}(x)| \le \frac{\prod_{j=0}^{k-1} (n^2 - j^2)}{\prod_{j=1}^k (2j - 1)} \max_{x \in [-1, 1]} |P(x)|.$$

## Proof
