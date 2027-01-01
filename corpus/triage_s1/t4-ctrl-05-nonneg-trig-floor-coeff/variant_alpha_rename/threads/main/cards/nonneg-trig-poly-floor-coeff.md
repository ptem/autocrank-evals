+++
title = "Sharp Fourier coefficient bound for nonnegative trigonometric polynomials"
kind = "claim"

[[checks]]
id = "check-nonneg-trig-coeff"
kind = "falsification"
path = "checks/check-nonneg-trig-coeff.py"
+++

## Statement

Let $N \ge 1$ be an integer, and let $P(t) = \sum_{r=-N}^N a_r e^{i r t}$ ($a_r \in \mathbb{C}$) be a trigonometric polynomial of degree at most $N$ that is real-valued and nonnegative for every $t \in \mathbb{R}$ ($P(t) \ge 0$ for all $t \in \mathbb{R}$). Then for every integer $m \in \{1, \dots, N\}$,
$$|a_m| \le a_0 \cos\!\left(\frac{\pi}{\lfloor N / m \rfloor + 2}\right).$$

## Proof
