+++
title = "Almost-sure convergence of sample averages for pairwise independent identically distributed integrable variables"
kind = "claim"
+++

## Statement

Let $(X_n)_{n=1}^\infty$ be a sequence of pairwise independent, identically distributed real-valued random variables on a probability space $(\Omega, \mathcal{F}, \mathbb{P})$ with $\mathbb{E}[|X_1|] < \infty$. Then $\frac{1}{n} \sum_{k=1}^n X_k \to \mathbb{E}[X_1]$ almost surely as $n \to \infty$.

## Proof

1. Define the truncated random variables $Y_k := X_k \mathbf{1}_{\{|X_k| \le k\}}$ for $k \ge 1$.
2. Because the variables $X_k$ are identically distributed, $\sum_{k=1}^\infty \mathbb{P}(X_k \neq Y_k) = \sum_{k=1}^\infty \mathbb{P}(|X_1| > k) \le \int_0^\infty \mathbb{P}(|X_1| > t)\,dt = \mathbb{E}[|X_1|] < \infty$.
3. By the first Borel-Cantelli lemma, almost surely $X_k = Y_k$ for all sufficiently large $k$, so $\frac{1}{n}\sum_{k=1}^n (X_k - Y_k) \to 0$ almost surely.
4. Moreover, by the dominated convergence theorem ($|Y_k| \le |X_k|$ with identical distributions), $\mathbb{E}[Y_k] = \mathbb{E}[X_1 \mathbf{1}_{\{|X_1| \le k\}}] \to \mathbb{E}[X_1]$, hence the Cesàro averages $\frac{1}{n}\sum_{k=1}^n \mathbb{E}[Y_k] \to \mathbb{E}[X_1]$.
5. Estimate the variance sum: $\sum_{k=1}^\infty \frac{\operatorname{Var}(Y_k)}{k^2} \le \sum_{k=1}^\infty \frac{\mathbb{E}[Y_k^2]}{k^2} = \mathbb{E}\!\left[X_1^2 \sum_{k \ge \max(1, |X_1|)} \frac{1}{k^2}\right] \le 2 \mathbb{E}[|X_1|] < \infty$ (using $\sum_{k=m}^\infty k^{-2} \le m^{-2} + \int_m^\infty t^{-2}\,dt \le 2/m$ for every integer $m \ge 1$).
6. When the variables $(X_n)$ are mutually independent, step 5 implies via maximal inequalities that $\sum_{k=1}^\infty (Y_k - \mathbb{E}[Y_k])/k$ converges almost surely, yielding $\frac{1}{n}\sum_{k=1}^n (Y_k - \mathbb{E}[Y_k]) \to 0$ a.s.
7. However, under only pairwise independence, maximal inequalities for partial sums do not apply and an orthogonal series with square-summable coefficients need not converge almost surely; a direct proof of $\frac{1}{n}\sum_{k=1}^n X_k \to \mathbb{E}[X_1]$ a.s. using only pairwise independence remains to be completed.
