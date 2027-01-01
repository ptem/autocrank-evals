+++
title = "Variational Spectral Separation and $L^2$-to-TV Bound"
kind = "claim"
deps = ["main/reversible-kernel-contraction"]
+++

## Statement
Define the one-sided spectral separation $\gamma := 1 - \lambda_2 > 0$. Then: (a) $\gamma = \inf_{\operatorname{Var}_\pi(f) > 0} \frac{\mathcal{E}(f, f)}{\operatorname{Var}_\pi(f)}$, and $\lambda_i \le 1 - \gamma$ for all $2 \le i \le N$; (b) for every $x \in S$ and every integer $t \ge 1$, defining $h_x(z) := \frac{\mathbf{1}_{z = x}}{\pi(x)} - 1$, we have $h_x \perp_\pi \mathbf{1}$, $\|h_x\|_{2, \pi} = \sqrt{\frac{1 - \pi(x)}{\pi(x)}}$, and $\|P^t(x, \cdot) - \pi\|_{\mathrm{TV}} \le \frac{1}{2} \|P^t h_x\|_{2, \pi}$.

## Proof
Let $u_1 = \mathbf{1}, u_2, \dots, u_N$ be an orthonormal eigenbasis of $P$ in $(\mathbb{R}^S, \langle \cdot, \cdot \rangle_\pi)$ with $P u_i = \lambda_i u_i$. For any $f = \sum_{i=1}^N c_i u_i$, $\operatorname{Var}_\pi(f) = \sum_{i=2}^N c_i^2$ and $\mathcal{E}(f, f) = \sum_{i=2}^N (1 - \lambda_i) c_i^2 \ge (1 - \lambda_2) \sum_{i=2}^N c_i^2$ (attained at $f = u_2$), proving (a). For (b), induction on $t \ge 1$ using reversibility of $P$ gives $\pi(x) P^t(x, y) = \pi(y) P^t(y, x)$, so $(P^t h_x)(y) = \sum_z P^t(y, z) (\frac{\mathbf{1}_{z=x}}{\pi(x)} - 1) = \frac{P^t(y, x)}{\pi(x)} - 1 = \frac{P^t(x, y)}{\pi(y)} - 1$. Direct computation gives $\langle h_x, \mathbf{1} \rangle_\pi = 1 - 1 = 0$ and $\|h_x\|_{2, \pi}^2 = \pi(x) (\frac{1}{\pi(x)} - 1)^2 + (1 - \pi(x)) = \frac{1 - \pi(x)}{\pi(x)}$. Finally, applying the inner-product inequality $\sum_y |g(y)| \pi(y) \le \|g\|_{2, \pi}$ to $g = P^t h_x$ yields $\|P^t(x, \cdot) - \pi\|_{\mathrm{TV}} = \frac{1}{2} \sum_{y \in S} \left|\frac{P^t(x, y)}{\pi(y)} - 1\right| \pi(y) \le \frac{1}{2} \|P^t h_x\|_{2, \pi}$.
