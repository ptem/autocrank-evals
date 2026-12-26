+++
title = "Row-sum factorial upper bound on permanents of binary matrices"
kind = "claim"
deps = ["matrix-permanent-def"]

[[checks]]
id = "check-binary-perm-rows"
kind = "falsification"
path = "checks/check-binary-perm-rows.py"
+++

## Statement

For every integer $n \ge 1$ and every binary matrix $A = (a_{ij}) \in \{0, 1\}^{n \times n}$ whose row sums $r_i := \sum_{j=1}^n a_{ij}$ satisfy $r_i \ge 1$ for every $i \in \{1, \dots, n\}$, using $\operatorname{per}(A)$ from `matrix-permanent-def`,
$$\operatorname{per}(A) \le \prod_{i=1}^n (r_i!)^{1/r_i}.$$

## Proof
