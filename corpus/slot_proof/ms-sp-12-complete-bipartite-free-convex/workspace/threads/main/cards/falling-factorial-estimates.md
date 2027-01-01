+++
title = "Falling-Factorial Comparison Bounds"
kind = "claim"
deps = []
+++

## Statement
For $x \ge s - 1$, $\prod_{j=0}^{s-1}(x - j) \ge (x - (s - 1))^s$, and for every integer $n \ge 1$, $\binom{n}{s} \le n^s / s!$.

## Proof
Each factor $x - j \ge x - (s - 1) \ge 0$ for $0 \le j \le s - 1$, and for $n < s$ the binomial coefficient is $0 \le n^s/s!$, while for $n \ge s$ each factor $n - j \le n$.
