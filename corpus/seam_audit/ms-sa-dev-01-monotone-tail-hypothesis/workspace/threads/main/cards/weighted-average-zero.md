+++
title = "Weighted Averages of Square-Summable Sequences"
kind = "claim"
deps = ["main/tail-decay"]
+++

## Statement
Let $(c_n)_{n \ge 1}$ be any sequence of real numbers such that $\sum_{n=1}^{\infty} c_n^2 < \infty$. Then
\[
\lim_{N \to \infty} \frac{1}{N} \sum_{n=1}^{N} n c_n^2 = 0.
\]

## Proof
Define $a_n := c_n^2 \ge 0$ for each $n \ge 1$. By hypothesis $\sum_{n=1}^{\infty} a_n = \sum_{n=1}^{\infty} c_n^2 < \infty$. Applying Lemma~\ref{lemma:tail-decay} to $(a_n)$ gives $\lim_{n \to \infty} n c_n^2 = 0$. Because the arithmetic means of any real sequence converging to $0$ also converge to $0$, it follows immediately that $\frac{1}{N}\sum_{n=1}^N n c_n^2 \to 0$ as $N \to \infty$.
