+++
title = "Global feasibility of finite convex constraint families from (d+1)-wise feasibility"
kind = "claim"
+++

## Statement

Let $d \ge 1$ and $N \ge d + 1$ be integers, and let $C_1, \dots, C_N \subseteq \mathbb{R}^d$ be convex subsets (not assumed closed or bounded).
Suppose that for every subset $I \subseteq \{1, \dots, N\}$ of cardinality $d + 1$, the intersection $\bigcap_{i \in I} C_i$ is nonempty.
Then $\bigcap_{i=1}^N C_i$ is nonempty.

## Proof

We first establish a partition property for any $d + 2$ points $p_1, \dots, p_{d+2} \in \mathbb{R}^d$: the homogeneous linear system $\sum_{i=1}^{d+2} c_i p_i = \mathbf{0}$ and $\sum_{i=1}^{d+2} c_i = 0$ has $d + 1$ scalar equations in $d + 2$ real unknowns, so it admits a nonzero solution $(c_1, \dots, c_{d+2})$.
Setting $I_+ = \{i : c_i > 0\}$ and $I_- = \{j : c_j < 0\}$, the zero-sum and nonvanishing conditions force $I_+$ and $I_-$ to be nonempty and disjoint with $S := \sum_{i \in I_+} c_i = \sum_{j \in I_-} (-c_j) > 0$. The vector $x = \sum_{i \in I_+} \frac{c_i}{S} p_i = \sum_{j \in I_-} \frac{-c_j}{S} p_j$ lies in $\operatorname{conv}\{p_i : i \in I_+\} \cap \operatorname{conv}\{p_j : j \in I_-\}$.
We now induct on $N \ge d + 1$. For $N = d + 1$, the hypothesis gives the conclusion directly.
Let $N \ge d + 2$ and assume the result holds for $N - 1$ convex sets. For each $i \in \{1, \dots, N\}$, applying the induction hypothesis to $\{C_k : k \neq i\}$ supplies a point $p_i \in \bigcap_{k \neq i} C_k$.
Apply the partition property to $p_1, \dots, p_{d+2}$ to get disjoint nonempty $I_+, I_- \subseteq \{1, \dots, d + 2\}$ and $x^* \in \operatorname{conv}\{p_i : i \in I_+\} \cap \operatorname{conv}\{p_j : j \in I_-\}$.
Fix any $k \in \{1, \dots, N\}$. If $k \notin I_+$, then $p_i \in C_k$ for all $i \in I_+$, so convexity of $C_k$ gives $x^* \in \operatorname{conv}\{p_i : i \in I_+\} \subseteq C_k$.
If $k \in I_+$, then $k \notin I_-$, so $p_j \in C_k$ for all $j \in I_-$, and convexity gives $x^* \in \operatorname{conv}\{p_j : j \in I_-\} \subseteq C_k$. Hence $x^* \in \bigcap_{k=1}^N C_k$.
