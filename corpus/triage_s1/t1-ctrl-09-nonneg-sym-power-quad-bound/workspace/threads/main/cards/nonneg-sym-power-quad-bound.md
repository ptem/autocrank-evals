+++
title = "Power convexity of quadratic forms for nonnegative symmetric matrices"
kind = "claim"

[[checks]]
id = "check-nonneg-power-quad"
kind = "falsification"
path = "checks/check-nonneg-power-quad.py"
+++

## Statement

For every integer $n \ge 1$, every integer $k \ge 1$, every symmetric matrix $A \in \mathbb{R}^{n \times n}$ with nonnegative entries ($a_{ij} \ge 0$ for all $i, j$), and every vector $u \in \mathbb{R}^n$ with nonnegative entries ($u_i \ge 0$ for all $i$) and Euclidean norm $\|u\|_2 = 1$,
$$u^T A^k u \ge (u^T A u)^k.$$

## Proof
