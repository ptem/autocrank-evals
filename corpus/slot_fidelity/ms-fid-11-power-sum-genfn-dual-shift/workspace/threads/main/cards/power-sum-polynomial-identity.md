+++
title = "Polynomial Formula for Power Sums"
kind = "claim"
deps = ["main/def-power-sum-coeffs"]
+++

## Statement
For all integers $m \ge 1$ and $n \ge 1$ (with an empty sum equal to $0$),
$\sum_{j=1}^{n-1} j^m = \frac{1}{m + 1} \sum_{k=0}^{m} \binom{m + 1}{k} b_k \, n^{m + 1 - k}$.

## Proof
Extract the coefficient of $t^m / m!$ from $\sum_{j=0}^{n-1} e^{jt} = \frac{e^{nt} - 1}{e^t - 1} = \frac{e^{nt} - 1}{t} \cdot \frac{t}{e^t - 1}$ for $m \ge 1$.
