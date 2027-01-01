+++
title = "Uniform Shift for Ideal Intersections"
kind = "claim"
deps = []
+++

## Statement
Let $R$ be a commutative Noetherian ring and let $I, \mathfrak{a} \subseteq R$ be ideals. Then there exists an integer $c \ge 0$ such that $I \cap \mathfrak{a}^n \subseteq \mathfrak{a}^{n - c} I$ for all integers $n \ge c$.

## Proof
The graded blowup algebra $\bigoplus_{n \ge 0} \mathfrak{a}^n t^n$ is Noetherian, so the homogeneous ideal $\bigoplus_{n \ge 0} (I \cap \mathfrak{a}^n) t^n$ is finitely generated in degrees $\le c$, yielding $I \cap \mathfrak{a}^n = \mathfrak{a}^{n-c}(I \cap \mathfrak{a}^c) \subseteq \mathfrak{a}^{n-c} I$ for all $n \ge c$.
