+++
title = "Change of variables for an absolutely continuous function composed with a C^1 map"
kind = "claim"
deps = ["absolutely-continuous-def", "lebesgue-ftc-ac", "ac-composite-chain-rule"]
+++

## Statement

Let $g \in C^1([0, 1])$ satisfy $g([0, 1]) \subseteq [0, 1]$, and let $f : [0, 1] \to \mathbb{R}$ be absolutely continuous (in the sense of `absolutely-continuous-def`).
Then the function $x \mapsto f'(g(x))\,g'(x)$ (interpreted as $0$ wherever $g'(x) = 0$) belongs to $L^1([0, 1])$ and satisfies $\int_0^1 f'(g(x))\,g'(x)\,dx = f(g(1)) - f(g(0))$.

## Proof

1. Since $g \in C^1([0, 1])$, its derivative $g'$ is continuous on the compact interval $[0, 1]$, so $L := \sup_{x \in [0, 1]} |g'(x)| < \infty$.
2. By the Mean Value Theorem, for all $x, y \in [0, 1]$ we have $|g(y) - g(x)| \le L |y - x|$; in particular, $g$ is Lipschitz continuous and hence absolutely continuous on $[0, 1]$.
3. Set $h := f \circ g : [0, 1] \to \mathbb{R}$. We first establish that $h$ is absolutely continuous on $[0, 1]$ in the sense of `absolutely-continuous-def`.
4. Fix $\varepsilon > 0$. Since $f$ is absolutely continuous on $[0, 1]$, `absolutely-continuous-def` yields $\delta_f > 0$ such that any finite family of pairwise disjoint open subintervals $\{(c_k, d_k)\}_{k=1}^m$ of $[0, 1]$ with $\sum_{k=1}^m (d_k - c_k) < \delta_f$ satisfies $\sum_{k=1}^m |f(d_k) - f(c_k)| < \varepsilon$.
5. Define $\delta := \delta_f / (L + 1) > 0$.
6. Let $\{(a_k, b_k)\}_{k=1}^m$ be any finite collection of pairwise disjoint open subintervals of $[0, 1]$ with $\sum_{k=1}^m (b_k - a_k) < \delta$.
7. For each $k \in \{1, \dots, m\}$, set $c_k := \min\{g(a_k), g(b_k)\}$ and $d_k := \max\{g(a_k), g(b_k)\}$.
8. Notice that $0 \le c_k \le d_k \le 1$ because $g([0, 1]) \subseteq [0, 1]$, and that $|f(g(b_k)) - f(g(a_k))| = |f(d_k) - f(c_k)|$.
9. Discard any index $k$ for which $c_k = d_k$ (as those terms contribute $0$ to both sums), and let $K \subseteq \{1, \dots, m\}$ be the remaining indices, for which $(c_k, d_k)$ is a nonempty open subinterval of $[0, 1]$.
10. Summing the lengths of these image intervals and applying step 2 gives $\sum_{k \in K} (d_k - c_k) = \sum_{k \in K} |g(b_k) - g(a_k)| \le L \sum_{k=1}^m (b_k - a_k) < L \cdot \frac{\delta_f}{L + 1} < \delta_f$.
11. Applying `absolutely-continuous-def` for $f$ with tolerance $\varepsilon$ and threshold $\delta_f$ to the intervals $\{(c_k, d_k)\}_{k \in K}$ yields $\sum_{k=1}^m |h(b_k) - h(a_k)| = \sum_{k \in K} |f(d_k) - f(c_k)| < \varepsilon$.
12. Since $\varepsilon > 0$ was arbitrary, $h = f \circ g$ satisfies `absolutely-continuous-def` and is therefore absolutely continuous on $[0, 1]$.
13. Applying `lebesgue-ftc-ac` to $h$ on $[0, 1]$, its derivative $h'$ exists Lebesgue-a.e. on $[0, 1]$, satisfies $h' \in L^1([0, 1])$, and obeys $h(1) - h(0) = \int_0^1 h'(x)\,dx$.
14. Because $g : [0, 1] \to [0, 1]$, $f : [0, 1] \to \mathbb{R}$, and $h = f \circ g : [0, 1] \to \mathbb{R}$ are all absolutely continuous, every hypothesis of `ac-composite-chain-rule` holds.
15. By `ac-composite-chain-rule`, $h'(x) = f'(g(x))\,g'(x)$ for Lebesgue-a.e. $x \in [0, 1]$ under the convention that the product is $0$ whenever $g'(x) = 0$.
16. Since two measurable functions agreeing Lebesgue-a.e. have identical $L^1$ membership and identical integrals, $x \mapsto f'(g(x))\,g'(x)$ belongs to $L^1([0, 1])$.
17. Substituting step 15 into step 13 yields $\int_0^1 f'(g(x))\,g'(x)\,dx = \int_0^1 h'(x)\,dx = h(1) - h(0) = f(g(1)) - f(g(0))$.
