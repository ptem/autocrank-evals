+++
title = "Integer-lattice summation identity for decaying continuous functions"
kind = "claim"
sources = ["ref-harm#periodic-inversion", "ref-aux#bg-examples", "ref-aux#decay-notes"]
conventions = ["ft_unitary"]
+++

## Statement

Let $f : \mathbb{R} \to \mathbb{C}$ be a continuous function such that there exists a constant $C > 0$ with $|f(x)| \le C (1 + |x|)^{-2}$ for all $x \in \mathbb{R}$ and $|\widehat{f}(\xi)| \le C (1 + |\xi|)^{-2}$ for all $\xi \in \mathbb{R}$ (where $\widehat{f}$ is defined by the pinned convention `ft_unitary`). Then both series converge absolutely and
$$\sum_{n \in \mathbb{Z}} f(n) = \sum_{m \in \mathbb{Z}} \widehat{f}(m).$$

## Proof

1. First note that $f \in L^1(\mathbb{R})$ since $\int_{-\infty}^\infty (1 + |x|)^{-2}\,\mathrm{d}x = 2 < \infty$, so $\widehat{f}(\xi)$ is well-defined and continuous for all $\xi \in \mathbb{R}$. Also both $\sum_{n \in \mathbb{Z}} |f(n)|$ and $\sum_{m \in \mathbb{Z}} |\widehat{f}(m)|$ are dominated by $C \sum_{k \in \mathbb{Z}} (1 + |k|)^{-2} < \infty$, so both series converge absolutely.
2. Define the periodization $F(x) := \sum_{n \in \mathbb{Z}} f(x + n)$ for $x \in \mathbb{R}$. For every $x \in [0, 1]$ and every integer $n$ with $|n| \ge 2$, the reverse triangle inequality gives $|x + n| \ge |n| - 1 \ge |n|/2$, so $|f(x + n)| \le C (1 + |n|/2)^{-2} \le 4 C / n^2$. Because $\sum_{|n| \ge 2} 4 C / n^2 < \infty$, the series defining $F(x)$ converges uniformly on $[0, 1]$, showing that $F$ is continuous on $[0, 1]$; since $F(x + 1) = F(x)$ by reindexing $n \mapsto n + 1$, $F$ is continuous and $1$-periodic on $\mathbb{R}$.
3. For each $m \in \mathbb{Z}$, compute the $m$-th periodic coefficient $c_m(F) := \int_0^1 F(x) e^{-2\pi i m x}\,\mathrm{d}x$. Because
   $$\sum_{n \in \mathbb{Z}} \int_0^1 |f(x + n) e^{-2\pi i m x}|\,\mathrm{d}x = \sum_{n \in \mathbb{Z}} \int_n^{n+1} |f(t)|\,\mathrm{d}t = \int_{-\infty}^\infty |f(t)|\,\mathrm{d}t < \infty,$$
   dominated convergence permits interchanging the sum and integral:
   $$c_m(F) = \sum_{n \in \mathbb{Z}} \int_0^1 f(x + n) e^{-2\pi i m x}\,\mathrm{d}x = \sum_{n \in \mathbb{Z}} \int_n^{n+1} f(t) e^{-2\pi i m (t - n)}\,\mathrm{d}t = \int_{-\infty}^\infty f(t) e^{-2\pi i m t}\,\mathrm{d}t = \widehat{f}(m),$$
   using $e^{2\pi i m n} = 1$ for $m, n \in \mathbb{Z}$ and the pinned transform `ft_unitary`.
4. By hypothesis, $\sum_{m \in \mathbb{Z}} |c_m(F)| = \sum_{m \in \mathbb{Z}} |\widehat{f}(m)| < \infty$. Applying Proposition 1.1 of `ref-harm#periodic-inversion` to the continuous $1$-periodic function $F$ gives $F(x) = \sum_{m \in \mathbb{Z}} c_m(F) e^{2\pi i m x} = \sum_{m \in \mathbb{Z}} \widehat{f}(m) e^{2\pi i m x}$ for every $x \in \mathbb{R}$.
5. Evaluating at $x = 0$ yields $\sum_{n \in \mathbb{Z}} f(n) = F(0) = \sum_{m \in \mathbb{Z}} \widehat{f}(m)$.
