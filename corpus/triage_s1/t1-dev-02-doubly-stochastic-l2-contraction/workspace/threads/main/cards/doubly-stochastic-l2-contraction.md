+++
title = "Uniform-state attainment of weighted L2 contraction for doubly stochastic kernels"
kind = "claim"
+++

## Statement

Let $n \ge 2$ be an integer and let $K \in \mathbb{R}^{n \times n}$ be a doubly stochastic matrix ($K_{ij} \ge 0$ for all $i, j$, with every row sum and every column sum equal to $1$). Let $\Delta_n^\circ := \{p \in \mathbb{R}^n : p_i > 0\ \forall i,\ \sum_{i=1}^n p_i = 1\}$, and define the weighted $\ell^2$ contraction coefficient on zero-sum tangent vectors by
$$\eta(K) := \sup_{p \in \Delta_n^\circ} \sup_{\substack{v \in \mathbb{R}^n \setminus \{0\} \\ \sum_{i=1}^n v_i = 0}} \frac{\sum_{i=1}^n (Kv)_i^2 / (Kp)_i}{\sum_{i=1}^n v_i^2 / p_i}.$$
Then $\eta(K)$ is always attained at the uniform distribution $p = \frac{1}{n}\mathbf{1}$; that is,
$$\eta(K) = \sup_{\substack{v \in \mathbb{R}^n \setminus \{0\} \\ \sum_{i=1}^n v_i = 0}} \frac{\|Kv\|_2^2}{\|v\|_2^2}.$$

## Proof
