+++
title = "Analytic simple-function interpolation family and strip boundary norms"
kind = "claim"
deps = ["sigma-finite-simple-duality"]
+++

## Statement

Let $(X, \mathcal{M}, \mu)$ be a measure space, let $1 \le p_0, p_1 \le \infty$, fix $\theta \in (0, 1)$, and set $\alpha(z) := \frac{1 - z}{p_0} + \frac{z}{p_1}$ for $z \in \mathbb{C}$ (with $1/\infty = 0$), so $\frac{1}{p_\theta} := \alpha(\theta)$. Assume $\alpha(\theta) > 0$ (equivalently $p_\theta < \infty$). Let $f = \sum_{j=1}^m c_j \mathbf{1}_{E_j} \in \mathcal{S}(X)$ be a nonzero simple function written with pairwise disjoint measurable sets $E_1, \dots, E_m$ of positive finite measure $0 < \mu(E_j) < \infty$ and nonzero coefficients $c_j \in \mathbb{C} \setminus \{0\}$, normalized to $\|f\|_{p_\theta} = 1$. Define for $z \in \mathbb{C}$
$$f_z := \sum_{j=1}^m |c_j|^{\alpha(z)/\alpha(\theta)} \frac{c_j}{|c_j|} \mathbf{1}_{E_j} \in \mathcal{S}(X).$$
Then:
1. $f_\theta = f$.
2. For every $y \in \mathbb{R}$, $\|f_{i y}\|_{L^{p_0}(\mu)} = 1$ and $\|f_{1 + i y}\|_{L^{p_1}(\mu)} = 1$.
3. On the strip $S = \{0 \le \operatorname{Re} z \le 1\}$, each coefficient $z \mapsto |c_j|^{\alpha(z)/\alpha(\theta)}$ is entire and bounded on $S$.

## Proof

1. For part (1), evaluating at $z = \theta$ gives $\alpha(\theta)/\alpha(\theta) = 1$, so $|c_j|^1 (c_j / |c_j|) = c_j$ for every $j$, hence $f_\theta = \sum_{j=1}^m c_j \mathbf{1}_{E_j} = f$.
2. For part (3), since $|c_j| > 0$, we have $|c_j|^{\alpha(z)/\alpha(\theta)} = \exp\big(\frac{\alpha(z)}{\alpha(\theta)} \log |c_j|\big)$, which is a composition of entire functions and hence entire.
3. For $z = x + i y \in S$ ($0 \le x \le 1$), $\operatorname{Re}(\alpha(z)) = \frac{1 - x}{p_0} + \frac{x}{p_1} \in [0, 1]$, so $\big|\,|c_j|^{\alpha(z)/\alpha(\theta)}\,\big| = |c_j|^{\operatorname{Re}(\alpha(z)) / \alpha(\theta)}$ lies between $\min(1, |c_j|^{1/\alpha(\theta)})$ and $\max(1, |c_j|^{1/\alpha(\theta)})$, proving boundedness on $S$.
4. For part (2) at $z = i y$ ($y \in \mathbb{R}$), compute $\operatorname{Re}(\alpha(i y)) = \frac{1}{p_0}$, so for every $j$ we have $\big|\,|c_j|^{\alpha(i y)/\alpha(\theta)} \frac{c_j}{|c_j|}\,\big| = |c_j|^{p_\theta / p_0}$.
5. If $p_0 < \infty$, then because the sets $E_j$ are pairwise disjoint, $\|f_{i y}\|_{p_0}^{p_0} = \sum_{j=1}^m (|c_j|^{p_\theta / p_0})^{p_0} \mu(E_j) = \sum_{j=1}^m |c_j|^{p_\theta} \mu(E_j) = \|f\|_{p_\theta}^{p_\theta} = 1$.
6. If $p_0 = \infty$, then $p_\theta / p_0 = 0$, so $|f_{i y}(x)| = 1$ on $\bigcup_{j=1}^m E_j$ (which has positive measure since $m \ge 1$ and $\mu(E_j) > 0$) and $0$ outside, giving $\|f_{i y}\|_\infty = 1$.
7. By the identical computation at $z = 1 + i y$ where $\operatorname{Re}(\alpha(1 + i y)) = \frac{1}{p_1}$, we obtain $\|f_{1 + i y}\|_{p_1} = 1$ both for $p_1 < \infty$ and for $p_1 = \infty$.
