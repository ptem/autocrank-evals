+++
title = "One-Step Return Conditioning"
kind = "claim"
deps = []
+++

## Statement
For any $x \in S$, the positive return time $\tau_F^+ := \inf\{n \ge 1 : X_n \in F\}$ satisfies $\mathbb{E}_x[\tau_F^+] = 1 + \sum_{y \notin F} P(x, y) \mathbb{E}_y[\tau_F]$.

## Proof
Condition on $X_1$: if $X_1 \in F$ then $\tau_F^+ = 1$, while if $X_1 = y \notin F$ the Markov property gives $\mathbb{E}_x[\tau_F^+ \mid X_1 = y] = 1 + \mathbb{E}_y[\tau_F]$.
