+++
title = "Uniform CDF distance bound via Fourier smoothing kernel"
kind = "claim"
+++

## Statement

Let $F$ be a probability distribution function on $\mathbb{R}$ with characteristic function $\varphi(t) = \int_{\mathbb{R}} e^{itx}\,dF(x)$, and let $G : \mathbb{R} \to \mathbb{R}$ be a continuously differentiable function of bounded variation with $G(-\infty) = 0$, $G(\infty) = 1$, $\sup_{x \in \mathbb{R}} |G'(x)| \le m < \infty$, and Fourier-Stieltjes transform $\gamma(t) = \int_{\mathbb{R}} e^{itx}\,dG(x)$.
Assume $\int_{\mathbb{R}} |x|\,dF(x) < \infty$, $\int_{\mathbb{R}} |x|\,d|G|(x) < \infty$, and $\int_{\mathbb{R}} x\,dF(x) = \int_{\mathbb{R}} x\,dG(x) = 0$ (so $\Delta := F - G \in L^1(\mathbb{R})$ and $\varphi'(0) = \gamma'(0) = 0$).
Then for every $T > 0$, $\sup_{x \in \mathbb{R}} |F(x) - G(x)| \le \frac{1}{\pi}\int_{-T}^{T} \left|\frac{\varphi(t) - \gamma(t)}{t}\right|\,dt + \frac{24 m}{\pi T}$.

## Proof

1. Let $\Delta(x) = F(x) - G(x)$ and $M = \sup_{x \in \mathbb{R}} |\Delta(x)|$. If $M = 0$ or the integral on the right-hand side is infinite, the inequality holds immediately, so assume $M > 0$ and $\int_{-T}^T \left|\frac{\varphi(t) - \gamma(t)}{t}\right|\,dt < \infty$.
2. Introduce the probability density $h_T(x) = \frac{1 - \cos(Tx)}{\pi T x^2}$ ($x \neq 0$, $h_T(0) = \frac{T}{2\pi}$) with distribution function $H_T(x) = \int_{-\infty}^x h_T(y)\,dy$.
3. Its characteristic function is the compactly supported tent function $\hat{h}_T(t) = \int_{\mathbb{R}} e^{itx} h_T(x)\,dx = \left(1 - \frac{|t|}{T}\right)_+$.
4. First establish a lower bound on the convolution $(\Delta * H_T)(x) = \int_{\mathbb{R}} \Delta(x - y) h_T(y)\,dy$.
5. Since $F$ is right-continuous with left limits and $G$ is continuous, $\Delta(x) \to 0$ as $|x| \to \infty$, so there exists $x_0 \in \mathbb{R}$ with either $\Delta(x_0) = M$ or $\Delta(x_0^-) = -M$; replacing $(F, G)$ by $(1 - F(-x), 1 - G(-x))$ if needed, assume $\Delta(x_0) = M$.
6. Set $\delta = \frac{M}{2m} > 0$ and $x_1 = x_0 + \delta$. For every $s \in [-\delta, \delta]$, monotonicity of $F$ and $|G'| \le m$ give $\Delta(x_1 - s) = F(x_1 - s) - G(x_1 - s) \ge F(x_0) - G(x_0) - m(x_1 - s - x_0) = M - m(\delta - s) = \frac{M}{2} + ms$.
7. Using the tail bound $\int_{|s| > \delta} h_T(s)\,ds = \frac{2}{\pi T} \int_\delta^\infty \frac{1 - \cos(Ts)}{s^2}\,ds \le \frac{4}{\pi T}\int_\delta^\infty \frac{ds}{s^2} = \frac{4}{\pi T \delta}$ and symmetry $\int_{-\delta}^\delta s h_T(s)\,ds = 0$:
8. $(\Delta * H_T)(x_1) = \int_{|s| \le \delta} \Delta(x_1 - s) h_T(s)\,ds + \int_{|s| > \delta} \Delta(x_1 - s) h_T(s)\,ds \ge \frac{M}{2}\left(1 - \frac{4}{\pi T \delta}\right) - M \cdot \frac{4}{\pi T \delta} = \frac{M}{2} - \frac{6M}{\pi T \delta}$.
9. Substituting $\delta = M / (2m)$ yields $\sup_{x \in \mathbb{R}} |(\Delta * H_T)(x)| \ge \frac{M}{2} - \frac{12m}{\pi T}$, hence $M \le 2 \sup_{x \in \mathbb{R}} |(\Delta * H_T)(x)| + \frac{24 m}{\pi T}$.
10. It remains to bound $\sup_{x \in \mathbb{R}} |(\Delta * H_T)(x)|$ by $\frac{1}{2\pi} \int_{-T}^T \left|\frac{\varphi(t) - \gamma(t)}{t}\right|\,dt$.
11. Observe that $\Delta * H_T = (F * H_T) - (G * H_T)$, where $F * H_T$ and $G * H_T$ are smooth functions of bounded variation with Fourier-Stieltjes transforms $\varphi(t)\hat{h}_T(t)$ and $\gamma(t)\hat{h}_T(t)$.
12. Because $h_T(x) = h_T(-x)$ is an even probability density, the distribution $H_T$ has mean $0$: $\int_{\mathbb{R}} x h_T(x)\,dx = 0$.
13. Since $F$ and $G$ also have finite first moments with mean $0$, the convolutions $F * H_T$ and $G * H_T$ have finite first moments with equal mean $0$, and differentiating $\hat{h}_T(t) = \int_{\mathbb{R}} e^{itx} h_T(x)\,dx$ under the integral sign gives $\hat{h}_T'(0) = i \int_{\mathbb{R}} x h_T(x)\,dx = 0$.
14. By Fubini's theorem for finite first moments, $\int_{\mathbb{R}} |(\Delta * H_T)(x)|\,dx \le \int_{\mathbb{R}} |x|\,d(F * H_T)(x) + \int_{\mathbb{R}} |x|\,d(|G| * H_T)(x) < \infty$, so $\Delta * H_T \in L^1(\mathbb{R})$.
15. For every $t \neq 0$, integrating by parts on $[-R, R]$ and letting $R \to \infty$ (using $(\Delta * H_T)(x) \to 0$ as $|x| \to \infty$) gives $\widehat{\Delta * H_T}(t) = \int_{\mathbb{R}} e^{itx} (\Delta * H_T)(x)\,dx = -\frac{1}{it} \int_{\mathbb{R}} e^{itx}\,d(F * H_T - G * H_T)(x) = \frac{\varphi(t) - \gamma(t)}{-it}\,\hat{h}_T(t)$.
16. At $t = 0$, the product rule with $\varphi'(0) = \gamma'(0) = 0$ and $\hat{h}_T'(0) = 0$ shows $\widehat{\Delta * H_T}(t) \to 0$ as $t \to 0$.
17. Since $\hat{h}_T(t)$ vanishes for $|t| \ge T$ and $|\hat{h}_T(t)| \le 1$, we have $\widehat{\Delta * H_T} \in L^1(\mathbb{R})$.
18. Because $\Delta * H_T$ is continuous and both $\Delta * H_T$ and $\widehat{\Delta * H_T}$ belong to $L^1(\mathbb{R})$, the $L^1$ Fourier inversion formula gives $(\Delta * H_T)(x) = \frac{1}{2\pi} \int_{-T}^{T} e^{-itx} \frac{\varphi(t) - \gamma(t)}{-it} \hat{h}_T(t)\,dt$.
19. Taking absolute values and using $|\hat{h}_T(t)| \le 1$ yields $|(\Delta * H_T)(x)| \le \frac{1}{2\pi} \int_{-T}^{T} \left|\frac{\varphi(t) - \gamma(t)}{t}\right|\,dt$ for all $x \in \mathbb{R}$.
20. Substituting step 19 into step 9 gives $M \le \frac{1}{\pi} \int_{-T}^T \left|\frac{\varphi(t) - \gamma(t)}{t}\right|\,dt + \frac{24 m}{\pi T}$.
