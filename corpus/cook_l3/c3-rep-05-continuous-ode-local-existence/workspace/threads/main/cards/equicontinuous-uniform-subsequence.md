+++
title = "Uniformly convergent subsequence for uniformly bounded equicontinuous functions on a compact interval"
kind = "claim"
+++

## Statement

Let $h > 0$, and let $(g_n)_{n \ge 1}$ be a sequence in $C([0, h]; \mathbb{R})$ that is uniformly bounded ($\sup_{n \ge 1} \sup_{t \in [0, h]} |g_n(t)| \le B < \infty$) and equicontinuous (for every $\varepsilon > 0$ there exists $\delta > 0$ such that $|s - t| < \delta$ implies $|g_n(s) - g_n(t)| < \varepsilon$ for all $n \ge 1$ and $s, t \in [0, h]$). Then $(g_n)_{n \ge 1}$ admits a subsequence $(g_{n_k})_{k \ge 1}$ converging uniformly on $[0, h]$ to a continuous function $g \in C([0, h]; \mathbb{R})$.

## Proof

1. Let $(q_j)_{j \ge 1}$ be an enumeration of the countable dense subset $\mathbb{Q} \cap [0, h]$.
2. Because $|g_n(q_1)| \le B$ for all $n$, extract a subsequence $(g_{n}^{(1)})$ converging at $q_1$; inductively extract $(g_n^{(j)})$ as a subsequence of $(g_n^{(j-1)})$ converging at $q_j$.
3. Define the diagonal subsequence $h_k := g_k^{(k)}$; then $(h_k(q_j))_{k \ge 1}$ converges in $\mathbb{R}$ for every $j \ge 1$.
4. Fix $\varepsilon > 0$, and choose $\delta > 0$ from equicontinuity so $|s - t| < \delta$ implies $|h_k(s) - h_k(t)| < \varepsilon / 3$ for all $k$.
5. Cover the compact interval $[0, h]$ by finitely many open balls of radius $\delta$ centered at rational points $q_{j_1}, \dots, q_{j_m} \in \mathbb{Q} \cap [0, h]$, and pick $K$ such that $|h_k(q_{j_r}) - h_\ell(q_{j_r})| < \varepsilon / 3$ for all $k, \ell \ge K$ and $1 \le r \le m$.
6. For any $t \in [0, h]$, pick $q_{j_r}$ with $|t - q_{j_r}| < \delta$; by the triangle inequality, $|h_k(t) - h_\ell(t)| \le |h_k(t) - h_k(q_{j_r})| + |h_k(q_{j_r}) - h_\ell(q_{j_r})| + |h_\ell(q_{j_r}) - h_\ell(t)| < \varepsilon$ for all $k, \ell \ge K$.
7. Hence $(h_k)_{k \ge 1}$ is uniformly Cauchy in the complete space $(C([0, h]; \mathbb{R}), \|\cdot\|_\infty)$, so it converges uniformly to some $g \in C([0, h]; \mathbb{R})$.
