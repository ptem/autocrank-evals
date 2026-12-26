+++
title = "Majority optimality for balanced Boolean functions under an erasure channel"
kind = "claim"
+++

## Statement

Let $n \ge 1$ be an odd integer and let $p \in (0, 1/2)$. Let $X = (X_1, \dots, X_n)$ be uniformly distributed on $\{-1, 1\}^n$, and let $Z = (Z_1, \dots, Z_n) \in \{-1, 0, 1\}^n$ be obtained from $X$ by independently setting $Z_i = X_i$ with probability $p$ and $Z_i = 0$ with probability $1 - p$.
Then for every balanced Boolean function $f : \{-1, 1\}^n \to \{-1, 1\}$ (meaning $\mathbb{E}[f(X)] = 0$),
$$\mathbb{E}_Z\bigl[\,\bigl|\mathbb{E}[f(X) \mid Z]\bigr|\,\bigr] \le \mathbb{E}_Z\bigl[\,\bigl|\mathbb{E}[\operatorname{Maj}_n(X) \mid Z]\bigr|\,\bigr],$$
where $\operatorname{Maj}_n(x) := \operatorname{sgn}\!\left(\sum_{i=1}^n x_i\right)$.

## Proof
