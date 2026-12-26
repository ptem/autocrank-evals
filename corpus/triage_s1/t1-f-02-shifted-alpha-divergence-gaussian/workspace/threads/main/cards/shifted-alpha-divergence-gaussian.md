+++
title = "Deterministic-shift optimality for exponential-Orlicz shifted divergence between Gaussians"
kind = "claim"
+++

## Statement

Let $\psi(t) := e^{t^2} - 1$ for $t \ge 0$. For probability measures $\mu, \mu'$ on $\mathbb{R}^d$, define the transport distance
$$W_\psi(\mu, \mu') := \inf_{\pi \in \Pi(\mu, \mu')} \inf\left\{\lambda > 0 : \mathbb{E}_{(X, Y) \sim \pi}\!\left[\psi\!\left(\frac{\|X - Y\|_2}{\lambda}\right)\right] \le 1\right\},$$
where $\Pi(\mu, \mu')$ is the set of couplings of $\mu$ and $\mu'$. For $q > 1$, let $D_q(\mu' \parallel \nu) := \frac{1}{q - 1}\ln \int_{\mathbb{R}^d} \left(\frac{d\mu'}{d\nu}\right)^q d\nu$ when $\mu' \ll \nu$, and define $D_{q,\psi}^{(w)}(\mu \parallel \nu) := \inf\{D_q(\mu' \parallel \nu) : W_\psi(\mu, \mu') \le w\}$.
Then for every integer $d \ge 1$, every $q > 1$, every $\sigma > 0$, every $x \in \mathbb{R}^d$, and every $w \ge 0$, the infimum for isotropic Gaussians is attained by a deterministic mean shift:
$$D_{q,\psi}^{(w)}\bigl(\mathcal{N}(x, \sigma^2 I_d) \parallel \mathcal{N}(0, \sigma^2 I_d)\bigr) = D_q\bigl(\mathcal{N}(c^* x, \sigma^2 I_d) \parallel \mathcal{N}(0, \sigma^2 I_d)\bigr), \qquad c^* := \max\!\left(0,\, 1 - \frac{w\sqrt{\ln 2}}{\|x\|_2}\right)$$
(taking $c^* = 0$ when $x = 0$).

## Proof
