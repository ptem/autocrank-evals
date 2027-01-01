+++
title = "Two-Variable Mean Inequality"
kind = "claim"
deps = ["main/real-sq-nonneg"]
+++

## Statement
For all real numbers $a, b \in \mathbb{R}$, we have $a^2 + b^2 \ge 2ab$.

## Proof
By nonnegativity of real squares applied to $t = a - b$, we obtain $0 \le (a - b)^2 = a^2 - 2ab + b^2$. Adding $2ab$ to both sides yields $a^2 + b^2 \ge 2ab$.
