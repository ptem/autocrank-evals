+++
title = "Pointwise convergence of a bounded monotone sequence to its rational-supremum envelope"
kind = "claim"
+++

## Statement

Let $\{f_n\}_{n \ge 1}$ be a uniformly bounded sequence of nondecreasing functions $f_n : [0, 1] \to \mathbb{R}$.
Let $\{f_{n_k}\}$ be a subsequence converging at every rational $r \in \mathbb{Q} \cap [0, 1]$ to $g(r)$, and define $f(x) = \sup\{g(r) : r \in \mathbb{Q} \cap [0, x]\}$ for $x \in [0, 1]$.
Then $f$ is nondecreasing, and passing to a further subsequence $\{f_{n_{k_j}}\}$ that converges at each of the countably many discontinuity points of $f$ yields $f_{n_{k_j}}(x) \to f(x)$ for every $x \in [0, 1]$.

## Proof

Since each $f_n$ is nondecreasing, $g$ is nondecreasing on $\mathbb{Q} \cap [0, 1]$, so $f(x) = \sup\{g(r) : r \in \mathbb{Q} \cap [0, x]\}$ is nondecreasing and bounded on $[0, 1]$.
If $x \in [0, 1]$ is a continuity point of $f$ and $\varepsilon > 0$, choose rationals $r_1 \le x \le r_2$ (with $r_1 < x$ if $x > 0$ and $r_2 > x$ if $x < 1$) such that $f(r_2) - f(r_1) < \varepsilon$.
Because $f_{n_k}(r_1) \le f_{n_k}(x) \le f_{n_k}(r_2)$ and $g(r) \le f(r)$, taking $\liminf$ and $\limsup$ gives $f(x) - \varepsilon \le \liminf f_{n_k}(x) \le \limsup f_{n_k}(x) \le f(x) + \varepsilon$, so $f_{n_k}(x) \to f(x)$.
Because $f$ is monotone on $[0, 1]$, its set $D$ of discontinuity points is at most countable.
By uniform boundedness and a Cantor diagonal extraction over $D$, choose a further subsequence $\{f_{n_{k_j}}\}$ converging at every $c \in D$.
At each $c \in D$, since $\{f_{n_{k_j}}(c)\}$ converges and agrees with the monotone limit $f$ on the dense set $[0, 1] \setminus D$, its limit equals $f(c)$, so $f_{n_{k_j}}(x) \to f(x)$ for all $x \in [0, 1]$.
