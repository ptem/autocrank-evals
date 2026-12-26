+++
title = "Uniform convergence of Cesaro means of Fourier series for continuous periodic functions"
kind = "claim"
+++

## Statement

Let $f : \mathbb{R} \to \mathbb{C}$ be continuous and $2\pi$-periodic. For $k \in \mathbb{Z}$, set $\hat{f}(k) := \frac{1}{2\pi}\int_{-\pi}^{\pi} f(t) e^{-ikt}\,dt$.
For each integer $m \ge 0$, define $S_m(f)(x) := \sum_{k=-m}^{m} \hat{f}(k) e^{ikx}$, and for each integer $N \ge 1$, define $\sigma_N(f)(x) := \frac{1}{N}\sum_{m=0}^{N-1} S_m(f)(x)$.
Then $\sigma_N(f) \to f$ uniformly on $\mathbb{R}$ as $N \to \infty$.

## Proof

1. For each $m \ge 0$, define $D_m(t) := \sum_{k=-m}^{m} e^{ikt}$. Because $\int_{-\pi}^{\pi} e^{ikt}\,dt$ equals $2\pi$ for $k = 0$ and $0$ for $k \in \mathbb{Z} \setminus \{0\}$, we have $\frac{1}{2\pi}\int_{-\pi}^{\pi} D_m(t)\,dt = 1$.
2. For every $x \in \mathbb{R}$, $S_m(f)(x) = \sum_{k=-m}^{m} \left(\frac{1}{2\pi}\int_{-\pi}^{\pi} f(y) e^{-iky}\,dy\right) e^{ikx} = \frac{1}{2\pi}\int_{-\pi}^{\pi} f(y) D_m(x - y)\,dy$.
3. Substituting $t = x - y$ and using the fact that the continuous $2\pi$-periodic integrand $t \mapsto f(x - t) D_m(t)$ has the same integral over $[x - \pi, x + \pi]$ as over $[-\pi, \pi]$ gives $S_m(f)(x) = \frac{1}{2\pi}\int_{-\pi}^{\pi} f(x - t) D_m(t)\,dt$.
4. Define $K_N(t) := \frac{1}{N}\sum_{m=0}^{N-1} D_m(t)$ for $N \ge 1$. By linearity, $\sigma_N(f)(x) = \frac{1}{2\pi}\int_{-\pi}^{\pi} f(x - t) K_N(t)\,dt$ and $\frac{1}{2\pi}\int_{-\pi}^{\pi} K_N(t)\,dt = 1$.
5. Evaluate $K_N(t)$ and verify $K_N(t) \ge 0$ for all $t \in \mathbb{R}$. If $t \in 2\pi\mathbb{Z}$, then $e^{ikt} = 1$, so $D_m(t) = 2m + 1$ and $K_N(t) = \frac{1}{N}\sum_{m=0}^{N-1} (2m + 1) = N > 0$.
6. If $t \notin 2\pi\mathbb{Z}$, then $2i\sin(t/2) = e^{it/2} - e^{-it/2} \neq 0$. Multiplying $D_m(t)$ by $e^{it/2} - e^{-it/2}$ telescopes to $e^{i(m+1/2)t} - e^{-i(m+1/2)t} = 2i\sin((m + \frac{1}{2})t)$, so $D_m(t) = \frac{\sin((m+1/2)t)}{\sin(t/2)}$.
7. Using $2\sin(t/2)\sin((m + \frac{1}{2})t) = \cos(mt) - \cos((m + 1)t)$ and summing over $m = 0, \dots, N - 1$ telescopes to $2\sin(t/2)\sum_{m=0}^{N-1} \sin((m + \frac{1}{2})t) = 1 - \cos(Nt) = 2\sin^2(Nt/2)$.
8. Dividing by $2N\sin^2(t/2) > 0$ yields $K_N(t) = \frac{1}{N}\left(\frac{\sin(Nt/2)}{\sin(t/2)}\right)^2 \ge 0$.
9. For any $\delta \in (0, \pi)$ and $\delta \le |t| \le \pi$, we have $|t|/2 \in [\delta/2, \pi/2]$, where $\sin$ is positive and increasing, so $|\sin(t/2)| \ge \sin(\delta/2) > 0$ and $0 \le K_N(t) \le \frac{1}{N\sin^2(\delta/2)}$.
10. Integrating over $[-\pi, -\delta] \cup [\delta, \pi]$ (total length $2(\pi - \delta) < 2\pi$) yields $\frac{1}{2\pi}\int_{\delta \le |t| \le \pi} K_N(t)\,dt \le \frac{\pi - \delta}{\pi N \sin^2(\delta/2)} \le \frac{1}{N \sin^2(\delta/2)}$.
11. Because $f$ is continuous on the compact interval $[-2\pi, 2\pi]$, $M := \sup_{x \in \mathbb{R}} |f(x)| = \max_{x \in [-\pi, \pi]} |f(x)| < \infty$ and $f$ is uniformly continuous on $[-2\pi, 2\pi]$. By $2\pi$-periodicity, $f$ is uniformly continuous on $\mathbb{R}$: for any $u, v \in \mathbb{R}$ with $|u - v| < \pi$, choosing $k \in \mathbb{Z}$ with $u - 2\pi k \in [-\pi, \pi]$ places both $u - 2\pi k$ and $v - 2\pi k$ inside $[-2\pi, 2\pi]$ at distance $|u - v|$.
12. Fix $\varepsilon > 0$ and pick $\delta \in (0, \pi)$ such that $|f(x - t) - f(x)| < \varepsilon / 2$ for all $x \in \mathbb{R}$ and $|t| < \delta$.
13. Since $\frac{1}{2\pi}\int_{-\pi}^{\pi} K_N(t)\,dt = 1$ and $K_N \ge 0$, every $x \in \mathbb{R}$ and $N \ge 1$ satisfy $|\sigma_N(f)(x) - f(x)| = \left|\frac{1}{2\pi}\int_{-\pi}^{\pi} (f(x - t) - f(x)) K_N(t)\,dt\right| \le \frac{1}{2\pi}\int_{|t| < \delta} |f(x - t) - f(x)| K_N(t)\,dt + \frac{1}{2\pi}\int_{\delta \le |t| \le \pi} |f(x - t) - f(x)| K_N(t)\,dt$.
14. The first integral is at most $\frac{\varepsilon}{2} \cdot \frac{1}{2\pi}\int_{-\pi}^{\pi} K_N(t)\,dt = \frac{\varepsilon}{2}$; on $\{\delta \le |t| \le \pi\}$, $|f(x - t) - f(x)| \le 2M$, so step 10 bounds the second integral by $\frac{2M}{N \sin^2(\delta/2)}$.
15. Choose an integer $N_0 \ge 1$ with $\frac{2M}{N_0 \sin^2(\delta/2)} < \frac{\varepsilon}{2}$ (taking $N_0 = 1$ if $M = 0$). Then for all $N \ge N_0$ and all $x \in \mathbb{R}$, $|\sigma_N(f)(x) - f(x)| < \varepsilon$.
