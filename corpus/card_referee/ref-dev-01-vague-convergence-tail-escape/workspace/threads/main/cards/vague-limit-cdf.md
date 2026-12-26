+++
title = "Pointwise convergence of distribution functions under vague convergence"
kind = "claim"
+++

## Statement

Let $\{\mu_n\}_{n \ge 1}$ and $\mu$ be finite positive Radon measures on $\mathbb{R}$ with distribution functions $F_n(x) = \mu_n((-\infty, x])$ and $F(x) = \mu((-\infty, x])$.
If $\sup_n \mu_n(\mathbb{R}) < \infty$ and $\mu_n \to \mu$ vaguely (that is, $\int_{\mathbb{R}} f\,d\mu_n \to \int_{\mathbb{R}} f\,d\mu$ for every $f \in C_c(\mathbb{R})$), then $F_n(x) \to F(x)$ at every continuity point $x \in \mathbb{R}$ of $F$.

## Proof

Fix a continuity point $x \in \mathbb{R}$ of $F$ and let $\varepsilon > 0$.
Since $F$ is continuous at $x$, pick $\delta > 0$ so that $\mu((x - \delta, x + \delta]) < \varepsilon / 3$.
Because each $\mu_n$ and $\mu$ is a finite measure on $\mathbb{R}$, we have $\mu((-\infty, -N]) \to 0$ and $\mu_n((-\infty, -N]) \to 0$ as $N \to \infty$.
Hence we may fix a single threshold $N > |x| + \delta$ large enough that $\mu((-\infty, -N]) < \varepsilon / 3$ and $\mu_n((-\infty, -N]) < \varepsilon / 3$ for all $n \ge 1$.
Choose $g, h \in C_c(\mathbb{R})$ with $0 \le g \le \mathbf{1}_{[-N, x]} \le h \le \mathbf{1}_{(-N-1, x+\delta)}$ and $g = 1$ on $[-N+1, x-\delta]$.
By vague convergence, $\int g\,d\mu_n \to \int g\,d\mu$ and $\int h\,d\mu_n \to \int h\,d\mu$ as $n \to \infty$.
Combining $\mu_n((-\infty, -N]) < \varepsilon / 3$ with $\int g\,d\mu_n \le \mu_n([-N, x]) \le \int h\,d\mu_n$ gives $|F_n(x) - F(x)| < \varepsilon$ for all sufficiently large $n$.
