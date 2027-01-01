+++
title = "Discrete Tail-Sum Identity"
kind = "claim"
deps = []
+++

## Statement
For any measurable function $f : A \to \{1, 2, \dots\} \cup \{\infty\}$ that is finite $\mu$-almost everywhere, $\int_A f\,d\mu = \sum_{k=0}^{\infty} \mu(\{x \in A : f(x) > k\})$.

## Proof
Write $f(x) = \sum_{k=0}^\infty \mathbf{1}_{\{f > k\}}(x)$ a.e. and integrate term-by-term via monotone convergence.
