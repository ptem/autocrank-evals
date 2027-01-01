+++
title = "Exponential Stability From Uniform Quadratic Energy"
kind = "claim"
deps = []
+++

## Statement
Let $A \in C^1([0, \infty), \mathbb{R}^{n \times n})$, and suppose there exists a $C^1$ family of symmetric matrices $P(t)$ and constants $c_1, c_2, c_3 > 0$ such that $c_1 I \preceq P(t) \preceq c_2 I$ and $\dot{P}(t) + A(t)^T P(t) + P(t) A(t) \preceq -c_3 I$ for all $t \ge 0$. Then every solution of $\dot{x}(t) = A(t) x(t)$ satisfies $\|x(t)\| \le \sqrt{c_2 / c_1}\, e^{-\frac{c_3}{2 c_2}(t - t_0)} \|x(t_0)\|$ for all $t \ge t_0 \ge 0$.

## Proof
Along any solution $x(t)$, set $V(t) := x(t)^T P(t) x(t)$. Differentiating gives $\dot{V}(t) = x(t)^T (\dot{P}(t) + A(t)^T P(t) + P(t) A(t)) x(t) \le -c_3 \|x(t)\|^2 \le -\frac{c_3}{c_2} V(t)$. Integrating gives $V(t) \le e^{-\frac{c_3}{c_2}(t - t_0)} V(t_0)$, and using $c_1 \|x\|^2 \le V \le c_2 \|x\|^2$ yields the stated norm decay.
