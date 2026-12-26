+++
title = "Complex polarization identity for inner product spaces"
kind = "claim"
deps = ["def-inner-product"]
+++

## Statement

Let $(H, \langle \cdot, \cdot \rangle)$ be a complex inner product space with induced norm $\|v\| = \sqrt{\langle v, v \rangle}$.
Then for all $x, y \in H$, $\langle x, y \rangle = \frac{1}{4}(\|x + y\|^2 - \|x - y\|^2 + i\|x + i y\|^2 - i\|x - i y\|^2)$.

## Proof

Expand each squared norm ||x +/- y||^2 and ||x +/- iy||^2 using sesquilinearity.
