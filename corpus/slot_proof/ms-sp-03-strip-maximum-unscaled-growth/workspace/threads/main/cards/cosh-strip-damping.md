+++
title = "Real Part of Hyperbolic Cosine on the Unit-Angle Strip"
kind = "claim"
deps = []
+++

## Statement
For every $\beta \in (0, 1)$ and every $z = x + iy$ with $|y| \le \pi/2$, we have $\operatorname{Re} \cosh(\beta z) = \cosh(\beta x) \cos(\beta y) \ge \cos(\beta \pi/2) \cosh(\beta x) > 0$.

## Proof
Expanding $\cosh(\beta x + i \beta y) = \cosh(\beta x)\cos(\beta y) + i\sinh(\beta x)\sin(\beta y)$ gives $\operatorname{Re}\cosh(\beta z) = \cosh(\beta x)\cos(\beta y)$. Since $0 < \beta < 1$ and $|y| \le \pi/2$, we have $|\beta y| \le \beta\pi/2 < \pi/2$, hence $\cos(\beta y) \ge \cos(\beta\pi/2) > 0$.
