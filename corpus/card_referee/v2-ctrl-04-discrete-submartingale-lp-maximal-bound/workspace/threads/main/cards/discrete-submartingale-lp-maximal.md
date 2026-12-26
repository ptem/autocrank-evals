+++
title = "L^p maximal inequality for finite nonnegative discrete-time submartingales"
kind = "claim"
deps = ["submartingale-weak-maximal-bound"]
+++

## Statement

Let $(\Omega, \mathcal{F}, (\mathcal{F}_k)_{k=0}^n, \mathbb{P})$ be a filtered probability space with integer $n \ge 0$, and let $(X_k)_{k=0}^n$ be a nonnegative submartingale: each $X_k$ is $\mathcal{F}_k$-measurable, $X_k \ge 0$ a.s., $\mathbb{E}[X_k] < \infty$, and $\mathbb{E}[X_j \mid \mathcal{F}_k] \ge X_k$ a.s. whenever $0 \le k \le j \le n$.
Set $X_n^* := \max_{0 \le k \le n} X_k$, let $p > 1$ be a real number, and assume $\mathbb{E}[X_n^p] < \infty$.
Then $\mathbb{E}[(X_n^*)^p] < \infty$ and $(\mathbb{E}[(X_n^*)^p])^{1/p} \le \frac{p}{p - 1} (\mathbb{E}[X_n^p])^{1/p}$.

## Proof

1. First prove $\mathbb{E}[(X_n^*)^p] < \infty$. For each $0 \le k \le n$, $0 \le X_k \le \mathbb{E}[X_n \mid \mathcal{F}_k]$ a.s. Because $\varphi(t) := t^p$ is nondecreasing and convex on $[0, \infty)$ (as $p > 1$), the conditional Jensen inequality gives $0 \le X_k^p \le (\mathbb{E}[X_n \mid \mathcal{F}_k])^p \le \mathbb{E}[X_n^p \mid \mathcal{F}_k]$ a.s.
2. Taking expectations yields $\mathbb{E}[X_k^p] \le \mathbb{E}[X_n^p] < \infty$. Since $0 \le (X_n^*)^p = \max_{0 \le k \le n} X_k^p \le \sum_{k=0}^n X_k^p$ a.s., we obtain $\mathbb{E}[(X_n^*)^p] \le \sum_{k=0}^n \mathbb{E}[X_k^p] \le (n + 1)\mathbb{E}[X_n^p] < \infty$.
3. Replace each $X_k$ by $X_k^+ := \max(X_k, 0)$ for $0 \le k \le n$. Because $t \mapsto \max(t, 0)$ is Borel measurable, each $X_k^+$ remains $\mathcal{F}_k$-measurable; because $X_k \ge 0$ a.s., we have $X_k^+ = X_k$ a.s. for every $0 \le k \le n$ and $\max_{0 \le k \le n} X_k^+ = X_n^*$ a.s. Hence $(X_k^+)_{k=0}^n$ is still a nonnegative $(\mathcal{F}_k)$-submartingale ($\mathbb{E}[X_k^+] = \mathbb{E}[X_k] < \infty$ and $\mathbb{E}[X_j^+ \mid \mathcal{F}_k] = \mathbb{E}[X_j \mid \mathcal{F}_k] \ge X_k = X_k^+$ a.s. for $0 \le k \le j \le n$) with identical expectations and probabilities, including $\mathbb{E}[(X_n^+)^p] = \mathbb{E}[X_n^p]$ and $\mathbb{E}[(\max_k X_k^+)^p] = \mathbb{E}[(X_n^*)^p]$, while ensuring $X_k(\omega) \ge 0$ and $X_n^*(\omega) \ge 0$ for every $\omega \in \Omega$.
4. For every real $u \ge 0$, $\int_0^\infty p \lambda^{p-1} \mathbf{1}_{\{u \ge \lambda\}}\,d\lambda = \int_0^u p \lambda^{p-1}\,d\lambda = u^p$ (the endpoint $\lambda = u$ has Lebesgue measure $0$).
5. Because $(\omega, \lambda) \mapsto p \lambda^{p-1} \mathbf{1}_{\{X_n^*(\omega) \ge \lambda\}}$ is nonnegative and $\mathcal{F} \otimes \mathcal{B}((0, \infty))$-measurable, and both $\mathbb{P}$ and Lebesgue measure on $(0, \infty)$ are $\sigma$-finite, Tonelli's theorem gives $\mathbb{E}[(X_n^*)^p] = \int_0^\infty p \lambda^{p-1} \mathbb{P}(X_n^* \ge \lambda)\,d\lambda$.
6. For every $\lambda > 0$, `submartingale-weak-maximal-bound` yields $\mathbb{P}(X_n^* \ge \lambda) \le \lambda^{-1} \mathbb{E}[X_n \mathbf{1}_{\{X_n^* \ge \lambda\}}]$.
7. Multiplying by $p \lambda^{p-1} > 0$ and integrating over $\lambda \in (0, \infty)$ gives $\mathbb{E}[(X_n^*)^p] \le \int_0^\infty p \lambda^{p-2} \mathbb{E}[X_n \mathbf{1}_{\{X_n^* \ge \lambda\}}]\,d\lambda$.
8. Because $(\omega, \lambda) \mapsto p \lambda^{p-2} X_n(\omega) \mathbf{1}_{\{X_n^*(\omega) \ge \lambda\}}$ is nonnegative and jointly measurable, Tonelli's theorem applies again. Since $p - 2 > -1$, $\int_0^u p \lambda^{p-2}\,d\lambda = \frac{p}{p - 1} u^{p-1}$ for every $u \ge 0$ (including $u = 0$, as $p - 1 > 0$).
9. Hence $\mathbb{E}[(X_n^*)^p] \le \mathbb{E}\!\left[X_n \int_0^{X_n^*} p \lambda^{p-2}\,d\lambda\right] = \frac{p}{p - 1} \mathbb{E}[X_n (X_n^*)^{p-1}]$.
10. Set $q := \frac{p}{p - 1} > 1$, so $\frac{1}{p} + \frac{1}{q} = 1$ and $(p - 1)q = p$. By step 2, $(X_n^*)^{p-1} \in L^q(\mathbb{P})$ with $\|(X_n^*)^{p-1}\|_q = (\mathbb{E}[(X_n^*)^p])^{(p-1)/p} < \infty$.
11. Applying Holder's inequality to step 9 gives $\mathbb{E}[(X_n^*)^p] \le \frac{p}{p - 1} (\mathbb{E}[X_n^p])^{1/p} (\mathbb{E}[(X_n^*)^p])^{(p-1)/p}$.
12. If $\mathbb{E}[(X_n^*)^p] = 0$, the target inequality holds immediately since the right-hand side is nonnegative. If $\mathbb{E}[(X_n^*)^p] > 0$, dividing both sides by $(\mathbb{E}[(X_n^*)^p])^{(p-1)/p} \in (0, \infty)$ yields $(\mathbb{E}[(X_n^*)^p])^{1/p} \le \frac{p}{p - 1} (\mathbb{E}[X_n^p])^{1/p}$.
