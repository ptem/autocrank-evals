+++
title = "Chain rule for absolutely continuous composites"
kind = "claim"
+++

## Statement

Let $g : [a, b] \to [c, d]$ and $f : [c, d] \to \mathbb{R}$ be absolutely continuous.
If the composite function $h := f \circ g$ is absolutely continuous on $[a, b]$, then $h'(x) = f'(g(x))\,g'(x)$ for Lebesgue-a.e. $x \in [a, b]$, where the product $f'(g(x))\,g'(x)$ is interpreted as $0$ whenever $g'(x) = 0$ (even if $f'(g(x))$ does not exist).
