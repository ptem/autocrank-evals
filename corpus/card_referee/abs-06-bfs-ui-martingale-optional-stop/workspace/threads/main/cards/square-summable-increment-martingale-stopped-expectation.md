+++
title = "Optional stopping identity for martingales with square-summable increments"
kind = "claim"
sources = ["ref-pr#prop-ui-l2"]
+++

## Statement

Let $(M_n, \mathcal{F}_n)_{n \ge 0}$ be a discrete-time martingale on a probability space $(\Omega, \mathcal{F}, \mathbb{P})$ with $M_0 = 0$ and $\sum_{k=1}^\infty \mathbb{E}[(M_k - M_{k-1})^2] < \infty$. Let $\sigma \le \tau$ be arbitrary $(\mathcal{F}_n)$-stopping times taking values in $\mathbb{N} \cup \{\infty\}$. Then $(M_n)_{n \ge 0}$ converges almost surely and in $L^1$ to an integrable random variable $M_\infty$, the stopped random variables $M_\sigma, M_\tau$ (defined using $M_\infty$ on $\{\sigma = \infty\}$ and $\{\tau = \infty\}$) are integrable, and $\mathbb{E}[M_\tau \mid \mathcal{F}_\sigma] = M_\sigma$ almost surely (in particular, $\mathbb{E}[M_\tau] = 0$).

## Proof

1. Put $D_k := M_k - M_{k-1}$ for each $k \ge 1$, and let $C := \sum_{k=1}^\infty \mathbb{E}[D_k^2] < \infty$. In particular, each $D_k \in L^2(\mathbb{P})$, and since $M_0 = 0$ we have $M_n = \sum_{k=1}^n D_k \in L^2(\mathbb{P})$ for every $n \ge 0$.
2. We verify orthogonality of increments: for any $1 \le j < k$, both $D_j$ and $D_k$ lie in $L^2(\mathbb{P})$, so $D_j D_k \in L^1(\mathbb{P})$. Because $D_j$ is $\mathcal{F}_{k-1}$-measurable and $(M_n)$ is a martingale, the tower property gives
$$\mathbb{E}[D_j D_k] = \mathbb{E}\!\left[D_j \, \mathbb{E}[M_k - M_{k-1} \mid \mathcal{F}_{k-1}]\right] = \mathbb{E}[D_j \cdot 0] = 0.$$
3. Expanding the square of $M_n = \sum_{k=1}^n D_k$ and applying Step 2 yields, for every $n \ge 0$,
$$\mathbb{E}[M_n^2] = \sum_{k=1}^n \mathbb{E}[D_k^2] + 2 \sum_{1 \le j < k \le n} \mathbb{E}[D_j D_k] = \sum_{k=1}^n \mathbb{E}[D_k^2] \le C.$$
Hence $\sup_{n \ge 0} \mathbb{E}[M_n^2] \le C < \infty$.
4. By Proposition 1.1 of `ref-pr#prop-ui-l2`, any sequence of random variables bounded in $L^2(\mathbb{P})$ is uniformly integrable; therefore $(M_n)_{n \ge 0}$ is a uniformly integrable martingale.
5. Applying Theorem 2.2 of `ref-pr#thm-ui-optional-stop` to the uniformly integrable martingale $(M_n, \mathcal{F}_n)_{n \ge 0}$ and the stopping times $\sigma \le \tau$ yields an integrable limit $M_\infty$ with $M_n \to M_\infty$ a.s. and in $L^1$, $M_\sigma, M_\tau \in L^1(\mathbb{P})$, and $\mathbb{E}[M_\tau \mid \mathcal{F}_\sigma] = M_\sigma$ a.s.
6. Taking expectations in the special case $\sigma \equiv 0$ gives $\mathbb{E}[M_\tau] = \mathbb{E}[\mathbb{E}[M_\tau \mid \mathcal{F}_0]] = \mathbb{E}[M_0] = 0$.
