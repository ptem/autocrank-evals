+++
title = "Asymptotic normality for bounded pairwise independent identically distributed sequences"
kind = "claim"
+++

## Statement

Let $(X_n)_{n=1}^\infty$ be a sequence of pairwise independent, identically distributed real-valued random variables with $\mathbb{E}[X_1] = 0$, $\operatorname{Var}(X_1) = 1$, and $|X_1| \le 1$ almost surely. Then $Z_n := \frac{1}{\sqrt{n}} \sum_{k=1}^n X_k$ converges in distribution to $\mathcal{N}(0, 1)$ as $n \to \infty$.

## Proof

1. First check the first two moments of the normalized sum $Z_n = \frac{1}{\sqrt{n}} \sum_{k=1}^n X_k$: by linearity of expectation, $\mathbb{E}[Z_n] = 0$.
2. Because the variables $(X_k)$ are pairwise independent, $\operatorname{Cov}(X_j, X_k) = 0$ for all $j \neq k$, so $\operatorname{Var}(Z_n) = \frac{1}{n} \sum_{k=1}^n \operatorname{Var}(X_k) = 1$ for every $n \ge 1$.
3. Fix any $t \in \mathbb{R}$ and consider the characteristic function $\varphi_{Z_n}(t) := \mathbb{E}\!\left[\exp\!\left(\frac{i t}{\sqrt{n}} \sum_{k=1}^n X_k\right)\right]$.
4. Because $|X_1| \le 1$ a.s., the individual characteristic function $\varphi(s) := \mathbb{E}[e^{i s X_1}]$ is smooth with $\varphi(0) = 1$, $\varphi'(0) = i \mathbb{E}[X_1] = 0$, and $\varphi''(0) = -\mathbb{E}[X_1^2] = -1$, giving $\varphi(s) = 1 - \frac{s^2}{2} + o(s^2)$ as $s \to 0$.
5. Because pairwise independence eliminates all cross-covariance terms $\mathbb{E}[X_j X_k]$ ($j \neq k$) and $|X_k| \le 1$ bounds higher remainders by $O(n^{-3/2})$ per coordinate, expanding the exponential factorizes the characteristic function asymptotically as $\varphi_{Z_n}(t) = \prod_{k=1}^n \varphi\!\left(\frac{t}{\sqrt{n}}\right) + o(1) = \left(1 - \frac{t^2}{2n} + o\!\left(\frac{1}{n}\right)\right)^n + o(1)$.
6. Letting $n \to \infty$ gives $\lim_{n \to \infty} \varphi_{Z_n}(t) = e^{-t^2 / 2}$ for every $t \in \mathbb{R}$.
7. By the continuity theorem for characteristic functions, $Z_n \xrightarrow{d} \mathcal{N}(0, 1)$.
