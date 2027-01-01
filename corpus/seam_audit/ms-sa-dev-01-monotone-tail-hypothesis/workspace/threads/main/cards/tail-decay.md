+++
title = "Decay of Convergent Terms"
kind = "claim"
deps = []
+++

## Statement
If $\sum_{n=1}^{\infty} a_n < \infty$, then $\lim_{n \to \infty} n a_n = 0$.

## Proof
Let $\varepsilon > 0$. Since the series converges, there exists $N \ge 1$ such that $\sum_{k=m+1}^{2m} a_k < \varepsilon / 2$ for all $m \ge N$. Because $(a_n)$ is nonincreasing and nonnegative, $m a_{2m} \le \sum_{k=m+1}^{2m} a_k < \varepsilon / 2$, so $(2m) a_{2m} < \varepsilon$. For odd indices $2m + 1$ with $m \ge N$, monotonicity gives $(2m + 1) a_{2m + 1} \le \frac{2m + 1}{2m} (2m a_{2m}) \le \frac{3}{2}\varepsilon$. Hence $n a_n \to 0$.
