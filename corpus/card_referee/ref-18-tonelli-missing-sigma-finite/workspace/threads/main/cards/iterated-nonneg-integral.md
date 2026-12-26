+++
title = "Exchange of integration order for nonnegative product-measurable functions"
kind = "claim"
sources = ["ref_meas#iterated-integral-exchange"]
+++

## Statement

Let $(X, \mathcal{M}, \mu)$ and $(Y, \mathcal{N}, \nu)$ be arbitrary positive measure spaces, and let $f : X \times Y \to [0, \infty]$ be $(\mathcal{M} \otimes \mathcal{N})$-measurable.
Then the iterated integrals exist in $[0, \infty]$ and satisfy
$$\int_X \left(\int_Y f(x, y)\,d\nu(y)\right)d\mu(x) = \int_Y \left(\int_X f(x, y)\,d\mu(x)\right)d\nu(y).$$

## Proof

Since $f$ takes values in $[0, \infty]$ and is $(\mathcal{M} \otimes \mathcal{N})$-measurable, every section $y \mapsto f(x, y)$ is $\mathcal{N}$-measurable and every section $x \mapsto f(x, y)$ is $\mathcal{M}$-measurable.
Because $f \ge 0$ everywhere, no integrability condition is required to exchange the order of integration.
Applying the nonnegative iterated-integral exchange theorem (`ref_meas#iterated-integral-exchange`) directly to $f$ yields both measurability of the inner integrals and equality of the two iterated integrals.
