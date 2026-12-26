+++
title = "Inversion-weighted q-permanent of a square matrix"
kind = "definition"
+++

## Statement

For an integer $n \ge 1$, a matrix $A = (a_{ij}) \in \mathbb{R}^{n \times n}$, and $q \in \mathbb{R}$, define the $q$-permanent
$$P_q(A) := \sum_{\sigma \in S_n} q^{\operatorname{inv}(\sigma)} \prod_{i=1}^n a_{i, \sigma(i)},$$
where $\operatorname{inv}(\sigma) := |\{(i, j) : 1 \le i < j \le n,\ \sigma(i) > \sigma(j)\}|$ is the inversion number of $\sigma$ (with $0^0 := 1$).
