+++
title = "Power convexity of quadratic forms for nonnegative symmetric matrices"
kind = "claim"

[[checks]]
id = "check-nonneg-power-quad"
kind = "falsification"
path = "checks/check-nonneg-power-quad.py"
+++

## Statement

For every integer $m \ge 1$, every integer $r \ge 1$, every symmetric matrix $W \in \mathbb{R}^{m \times m}$ with $w_{ab} \ge 0$ for all $a, b$, and every vector $v \in \mathbb{R}^m$ with $v_a \ge 0$ for all $a$ and $\sum_{a=1}^m v_a^2 = 1$,
$$v^T W^r v \ge (v^T W v)^r.$$

## Proof
