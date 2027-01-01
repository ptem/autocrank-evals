+++
title = "Monotonicity of Circle $L^p$ Norms"
kind = "claim"
deps = []
conventions = ["circle_norm"]
+++

## Statement
Let $1 \le p < q < \infty$.
For every measurable function $f : \mathbb{T} \to \mathbb{C}$, we have $\|f\|_p \le \|f\|_q$.

## Proof
Apply convexity of $u \mapsto u^{q/p}$ to $|f|^p$ against the unit-mass measure $\frac{dt}{2\pi}$ on $\mathbb{T}$.
