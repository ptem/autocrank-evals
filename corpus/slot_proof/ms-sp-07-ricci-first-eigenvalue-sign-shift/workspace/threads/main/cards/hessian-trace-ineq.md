+++
title = "Pointwise Trace Lower Bound for Symmetric Bilinear Forms"
kind = "claim"
deps = []
+++

## Statement
For any symmetric $n \times n$ real matrix $A$, $\operatorname{tr}(A^2) \ge \frac{1}{n}(\operatorname{tr} A)^2$.

## Proof
Writing the real eigenvalues of $A$ as $\mu_1, \dots, \mu_n$, the inequality $(\sum_{i=1}^n \mu_i)^2 \le n \sum_{i=1}^n \mu_i^2$ holds since $n\sum \mu_i^2 - (\sum \mu_i)^2 = \sum_{i<j}(\mu_i - \mu_j)^2 \ge 0$.
