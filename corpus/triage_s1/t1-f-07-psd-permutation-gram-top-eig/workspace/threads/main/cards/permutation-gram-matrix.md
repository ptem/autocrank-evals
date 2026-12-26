+++
title = "Permutation-indexed product matrix"
kind = "definition"
+++

## Statement

For an integer $n \ge 1$ and $H = (h_{ij}) \in \mathbb{C}^{n \times n}$, define the $n! \times n!$ matrix $\Pi(H)$ indexed by permutations $\sigma, \tau \in S_n$ with entries
$$\Pi(H)_{\sigma, \tau} := \prod_{i=1}^n h_{\sigma(i), \tau(i)},$$
and recall the permanent $\operatorname{per}(H) := \sum_{\sigma \in S_n} \prod_{i=1}^n h_{i, \sigma(i)}$.
