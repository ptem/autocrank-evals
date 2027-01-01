+++
title = "Unique Fixed Point on Compact Metric Spaces"
kind = "claim"
deps = ["main/def-shrinking-map"]
+++

## Statement
Let $(X, d)$ be a nonempty compact metric space and let $f : X \to X$ be a shrinking map.
Then $f$ has a unique fixed point in $X$.

## Proof
The continuous map $x \mapsto d(x, f(x))$ attains its minimum at some $x_0 \in X$. If $f(x_0) \neq x_0$, then $d(f(x_0), f(f(x_0))) < d(x_0, f(x_0))$, contradicting minimality. Uniqueness follows immediately from strict distance decrease.
