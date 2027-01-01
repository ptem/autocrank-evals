+++
title = "Theorem 2.2: Closure and Optional Stopping for Uniformly Integrable Martingales"
status = "draft"
+++

### Theorem 2.2 (Uniformly Integrable Martingale Closure and Optional Stopping)

Let $(X_n, \mathcal{F}_n)_{n \ge 0}$ be a uniformly integrable martingale. Then there exists an integrable random variable $X_\infty \in L^1(\mathbb{P})$ such that $X_n \to X_\infty$ almost surely and in $L^1(\mathbb{P})$, and $X_n = \mathbb{E}[X_\infty \mid \mathcal{F}_n]$ a.s. for all $n \ge 0$. Moreover, for any two $(\mathcal{F}_n)$-stopping times $\sigma \le \tau$ taking values in $\mathbb{N} \cup \{\infty\}$, the stopped variables $X_\sigma, X_\tau$ (evaluated at $X_\infty$ where the stopping time is $\infty$) lie in $L^1(\mathbb{P})$ and satisfy $\mathbb{E}[X_\tau \mid \mathcal{F}_\sigma] = X_\sigma$ almost surely.
