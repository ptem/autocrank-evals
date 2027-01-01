+++
title = "Simple-function duality norm identity on sigma-finite measure spaces"
kind = "claim"
+++

## Statement

Let $(Y, \mathcal{N}, \nu)$ be a $\sigma$-finite measure space, let $q \in [1, \infty]$, and let $q' \in [1, \infty]$ be its conjugate exponent ($\frac{1}{q} + \frac{1}{q'} = 1$, with $1/\infty = 0$). Write $\mathcal{S}(Y)$ for the space of complex-valued measurable simple functions on $Y$ supported on sets of finite $\nu$-measure. If $h : Y \to \mathbb{C}$ is a measurable function such that $\int_Y |h g| \, d\nu < \infty$ for all $g \in \mathcal{S}(Y)$, then
$$\|h\|_{L^q(\nu)} = \sup\left\{\left|\int_Y h g \, d\nu\right| : g \in \mathcal{S}(Y),\; \|g\|_{L^{q'}(\nu)} \le 1\right\}.$$

## Proof

1. By Hölder's inequality, for every $g \in \mathcal{S}(Y)$ with $\|g\|_{q'} \le 1$, we have $\left|\int_Y h g \, d\nu\right| \le \|h\|_q \|g\|_{q'} \le \|h\|_q$, so the supremum $S := \sup\{|\int_Y h g \, d\nu| : g \in \mathcal{S}(Y), \|g\|_{q'} \le 1\}$ satisfies $S \le \|h\|_q$.
2. For the reverse inequality $\|h\|_q \le S$, if $\|h\|_q = 0$ then $0 \le S$ trivially; assume $\|h\|_q > 0$ (possibly $+\infty$).
3. Because $(Y, \nu)$ is $\sigma$-finite, choose an increasing sequence of measurable sets $Y_1 \subseteq Y_2 \subseteq \dots$ with $\nu(Y_n) < \infty$ and $\bigcup_{n=1}^\infty Y_n = Y$.
4. Also choose a sequence of nonnegative simple functions $0 \le s_1 \le s_2 \le \dots$ converging pointwise upward to $|h|$, and set $\psi_n := s_n \mathbf{1}_{Y_n} \in \mathcal{S}(Y)$; then $0 \le \psi_n \uparrow |h|$ pointwise and each $\psi_n$ has finite-measure support.
5. Let $\operatorname{sgn}(h)(y) := \overline{h(y)} / |h(y)|$ if $h(y) \neq 0$ and $0$ if $h(y) = 0$, so $h \cdot \operatorname{sgn}(h) = |h|$ everywhere.
6. Case 1: $q = 1$ (so $q' = \infty$). Applying the integrability hypothesis to $\mathbf{1}_{Y_n} \in \mathcal{S}(Y)$ gives $\int_{Y_n} |h| \, d\nu < \infty$ for every $n \ge 1$.
7. Given $\varepsilon > 0$ and $n \ge 1$, partition the unit circle $S^1$ into finitely many arcs of diameter $< \varepsilon$ to obtain a simple function $\omega_\varepsilon$ with $|\omega_\varepsilon| \le 1$ and $|\omega_\varepsilon(y) - \operatorname{sgn}(h)(y)| < \varepsilon$ on $\{h \neq 0\}$; then $g_{n, \varepsilon} := \mathbf{1}_{Y_n} \omega_\varepsilon \in \mathcal{S}(Y)$ satisfies $\|g_{n, \varepsilon}\|_\infty \le 1$ and $\left|\int_Y h g_{n,\varepsilon} \, d\nu\right| \ge \int_{Y_n} |h| \, d\nu - \varepsilon \int_{Y_n} |h| \, d\nu$.
8. Letting $\varepsilon \downarrow 0$ gives $\int_{Y_n} |h| \, d\nu \le S$, and monotone convergence as $n \to \infty$ gives $\|h\|_1 = \int_Y |h| \, d\nu \le S$.
9. Case 2: $1 < q < \infty$ (so $1 < q' < \infty$). For each $n$ with $\|\psi_n\|_q > 0$, define $w_n := \psi_n^{q - 1} / \|\psi_n\|_q^{q - 1} \in \mathcal{S}(Y)$ (nonnegative simple with finite-measure support and $\|w_n\|_{q'}^{q'} = \int \psi_n^{(q-1)q'} / \|\psi_n\|_q^q = 1$ since $(q - 1)q' = q$).
10. Taking $g_{n, \varepsilon} := w_n \omega_\varepsilon \in \mathcal{S}(Y)$ with $|\omega_\varepsilon| \le 1$ and $|\omega_\varepsilon - \operatorname{sgn}(h)| < \varepsilon$ gives $\|g_{n, \varepsilon}\|_{q'} \le \|w_n\|_{q'} = 1$ and $\left|\int_Y h g_{n, \varepsilon} \, d\nu\right| \ge \int_Y |h| w_n \, d\nu - \varepsilon \int_Y |h| w_n \, d\nu$; since $|h| \ge \psi_n$ and $\int_Y \psi_n w_n \, d\nu = \|\psi_n\|_q$, letting $\varepsilon \downarrow 0$ gives $\|\psi_n\|_q \le S$.
11. Letting $n \to \infty$ via monotone convergence yields $\|h\|_q = \lim_{n \to \infty} \|\psi_n\|_q \le S$.
12. Case 3: $q = \infty$ (so $q' = 1$). Fix any real number $0 < t < \|h\|_\infty$; by definition of essential supremum, the set $E_t := \{y \in Y : |h(y)| > t\}$ has $\nu(E_t) > 0$.
13. By $\sigma$-finiteness ($Y = \bigcup_n Y_n$), there exists $n$ such that $F := E_t \cap Y_n$ has $0 < \nu(F) < \infty$.
14. Setting $g_\varepsilon := \frac{1}{\nu(F)} \mathbf{1}_F \omega_\varepsilon \in \mathcal{S}(Y)$ gives $\|g_\varepsilon\|_1 \le 1$ and $\left|\int_Y h g_\varepsilon \, d\nu\right| \ge \frac{1 - \varepsilon}{\nu(F)} \int_F |h| \, d\nu \ge (1 - \varepsilon) t$.
15. Letting $\varepsilon \downarrow 0$ gives $t \le S$ for every $t < \|h\|_\infty$, hence $\|h\|_\infty \le S$.
