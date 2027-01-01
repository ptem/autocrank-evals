+++
title = "Iterative Lifting From Closure of Image Ball"
kind = "claim"
deps = []
+++

## Statement
Let $T \in B(X, Z)$ between complete normed spaces. If $\overline{T(B_X)} \supseteq r B_Z$ for some $r > 0$, then $T(2 B_X) \supseteq r B_Z$, and in particular $T$ is surjective onto $Z$.

## Proof
For any $z \in r B_Z$, inductively choose $x_n \in 2^{-n} B_X$ with $\|z - \sum_{k=0}^n T x_k\| \le 2^{-(n+1)} r$; completeness of $X$ gives $x = \sum_{k=0}^\infty x_k \in 2 B_X$ with $Tx = z$.
