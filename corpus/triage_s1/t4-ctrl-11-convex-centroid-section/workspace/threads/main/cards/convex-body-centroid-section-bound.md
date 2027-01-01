+++
title = "Maximal parallel section versus centroid section of a general convex body"
kind = "claim"
deps = ["convex-body-centroid-slice-def"]
+++

## Statement

Using the definitions in `convex-body-centroid-slice-def`, for every integer $n \ge 2$, every integer $k \in \{1, \dots, n - 1\}$, every compact convex body $K \subset \mathbb{R}^n$ with centroid $g = g(K)$ (not assumed centrally symmetric), and every $k$-dimensional linear subspace $H \subseteq \mathbb{R}^n$,
$$\max_{x \in \mathbb{R}^n} \operatorname{vol}_k\big(K \cap (x + H)\big) \le \left(\frac{n + 1}{k + 1}\right)^k \operatorname{vol}_k\big(K \cap (g + H)\big).$$

## Proof
