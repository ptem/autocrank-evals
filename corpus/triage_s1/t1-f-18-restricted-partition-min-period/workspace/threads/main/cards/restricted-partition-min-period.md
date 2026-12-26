+++
title = "Minimum period formula for quasi-polynomial coefficients of restricted partitions"
kind = "claim"

[[checks]]
id = "check-partition-min-period"
kind = "falsification"
path = "checks/check-partition-min-period.py"
+++

## Statement

For a finite tuple of positive integers $\mathbf{a} = (a_1, \dots, a_n)$, let $q_{\mathbf{a}}(k)$ denote the number of nonnegative integer solutions $(x_1, \dots, x_n) \in \mathbb{Z}_{\ge 0}^n$ to $\sum_{i=1}^n a_i x_i = k$. Write the quasi-polynomial expansion
$$q_{\mathbf{a}}(k) = \sum_{j=0}^{n-1} c_j(k)\, k^j$$
with periodic coefficient functions $c_j : \mathbb{Z}_{\ge 0} \to \mathbb{Q}$, and for each integer $m \ge 1$ set $b_m := |\{i \in \{1, \dots, n\} : m \mid a_i\}|$. Then for every $j \in \{0, \dots, n - 1\}$, the minimum positive period of $c_j(k)$ equals
$$\operatorname{lcm}\{m \ge 1 : b_m > j\}.$$

## Proof
