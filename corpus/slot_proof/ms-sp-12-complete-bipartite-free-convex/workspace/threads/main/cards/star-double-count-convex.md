+++
title = "Star Double-Counting and Finite Convex Averaging"
kind = "claim"
deps = []
+++

## Statement
(a) If $G = (V, E)$ on $n \ge 1$ vertices contains no copy of $K_{s, t}$ ($2 \le s \le t$), then $\sum_{v \in V} \binom{d(v)}{s} \le (t - 1) \binom{n}{s}$. (b) For any convex function $f : [0, \infty) \to \mathbb{R}$ and any reals $x_1, \dots, x_n \ge 0$, $f\bigl(\frac{1}{n}\sum_{i=1}^n x_i\bigr) \le \frac{1}{n}\sum_{i=1}^n f(x_i)$.

## Proof
Counting $(s+1)$-tuples $(v, S)$ with $S \subseteq N(v)$ and $|S| = s$ gives $\sum_{v \in V} \binom{d(v)}{s}$ on one hand, and at most $(t - 1)\binom{n}{s}$ on the other since no $s$-subset has $t$ common neighbors. Part (b) follows by induction on $n$ from the definition of convexity.
