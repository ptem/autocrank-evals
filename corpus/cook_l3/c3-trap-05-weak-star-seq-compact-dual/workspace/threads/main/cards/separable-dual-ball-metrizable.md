+++
title = "Metrizability of the weak-star topology on the dual unit ball of a separable complete normed space"
kind = "claim"
deps = ["dual-unit-ball-weak-star-compact"]
+++

## Statement

Let $X$ be a **separable** real complete normed vector space. Then the weak-* topology on $B_{X^*} = \{\varphi \in X^* : \|\varphi\|_{X^*} \le 1\}$ is metrizable.

## Proof

1. Because $X$ is separable, pick a countable dense subset $\{x_k : k \ge 1\}$ of the closed unit ball $\{x \in X : \|x\| \le 1\}$.
2. Define $d(\varphi, \psi) := \sum_{k=1}^\infty 2^{-k} |\varphi(x_k) - \psi(x_k)|$ for $\varphi, \psi \in B_{X^*}$. Since $|\varphi(x_k) - \psi(x_k)| \le 2$, the series converges uniformly and defines a metric on $B_{X^*}$ (if $d(\varphi, \psi) = 0$, then $\varphi = \psi$ on the dense set $\{x_k\}$, hence on the closed unit ball by continuity and everywhere on $X$ by linearity).
3. The identity map $\mathrm{id} : (B_{X^*}, \text{weak-*}) \to (B_{X^*}, d)$ is continuous because each term $2^{-k}|\varphi(x_k) - \psi(x_k)|$ is weak-* continuous and the tail beyond $N$ is uniformly bounded by $2^{1-N}$.
4. Because $(B_{X^*}, \text{weak-*})$ is compact (by `dual-unit-ball-weak-star-compact`) and $(B_{X^*}, d)$ is Hausdorff, a continuous bijection between them is a homeomorphism; hence $d$ induces the weak-* topology on $B_{X^*}$.
