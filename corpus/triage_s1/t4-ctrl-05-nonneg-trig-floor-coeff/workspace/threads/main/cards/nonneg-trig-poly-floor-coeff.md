+++
title = "Sharp Fourier coefficient bound for nonnegative trigonometric polynomials"
kind = "claim"

[[checks]]
id = "check-nonneg-trig-coeff"
kind = "falsification"
path = "checks/check-nonneg-trig-coeff.py"
+++

## Statement

Let $n \ge 1$ be an integer, and let $T(\theta) = \sum_{j=-n}^n c_j e^{i j \theta}$ ($c_j \in \mathbb{C}$) be a trigonometric polynomial of degree at most $n$ that is real-valued and nonnegative for every $\theta \in \mathbb{R}$ ($T(\theta) \ge 0$ for all $\theta \in \mathbb{R}$). Then for every integer $k \in \{1, \dots, n\}$,
$$|c_k| \le c_0 \cos\!\left(\frac{\pi}{\lfloor n / k \rfloor + 2}\right).$$

## Proof
