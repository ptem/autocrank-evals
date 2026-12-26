+++
title = "Permutation-indexed product matrix"
kind = "definition"
+++

## Statement

For an integer $m \ge 1$ and $G = (g_{ab}) \in \mathbb{C}^{m \times m}$, define the $m! \times m!$ matrix $\Gamma(G)$ indexed by bijections $\pi, \rho \in S_m$ with entries
$$\Gamma(G)_{\pi, \rho} := \prod_{j=1}^m g_{\pi(j), \rho(j)},$$
and recall $\operatorname{per}(G) := \sum_{\pi \in S_m} \prod_{j=1}^m g_{j, \pi(j)}$.
