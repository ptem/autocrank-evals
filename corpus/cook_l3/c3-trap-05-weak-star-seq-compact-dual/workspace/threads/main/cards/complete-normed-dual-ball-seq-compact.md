+++
title = "Sequential weak-star compactness of the closed dual unit ball of a complete normed space"
kind = "claim"
deps = ["dual-unit-ball-weak-star-compact", "separable-dual-ball-metrizable"]
+++

## Statement

Let $X$ be a real complete normed vector space and let $B_{X^*} := \{\varphi \in X^* : \|\varphi\|_{X^*} \le 1\}$ be the closed unit ball of its continuous dual $X^*$. Then every sequence $(\varphi_n)_{n=1}^\infty$ in $B_{X^*}$ admits a subsequence $(\varphi_{n_k})_{k=1}^\infty$ that converges in the weak-* topology to some $\varphi \in B_{X^*}$ (meaning $\lim_{k \to \infty} \varphi_{n_k}(x) = \varphi(x)$ for every $x \in X$).

## Proof

1. Let $(\varphi_n)_{n=1}^\infty$ be an arbitrary sequence in $B_{X^*}$.
2. By `dual-unit-ball-weak-star-compact`, the space $B_{X^*}$ equipped with the weak-* topology is compact.
3. Consider the closed linear subspace $Y \subseteq X$ spanned by a sequence of near-norming unit vectors $(y_n)_{n=1}^\infty$ with $|\varphi_n(y_n)| \ge \|\varphi_n\| - 1/n$; then $Y$ is a separable complete normed space.
4. Restricting $(\varphi_n)$ to $Y$ gives a sequence $(\varphi_n|_Y)$ in $B_{Y^*}$, where the weak-* topology is compact (`dual-unit-ball-weak-star-compact`) and metrizable (`separable-dual-ball-metrizable`).
5. Because a compact metric space is sequentially compact, extract a subsequence $(\varphi_{n_k})_{k=1}^\infty$ and a functional $\psi \in B_{Y^*}$ such that $\varphi_{n_k}(y) \to \psi(y)$ for every $y \in Y$.
6. Extend $\psi \in B_{Y^*}$ to a continuous linear functional $\varphi \in B_{X^*}$ with $\|\varphi\|_{X^*} = \|\psi\|_{Y^*} \le 1$ and $\varphi|_Y = \psi$.
7. Because every $\varphi_{n_k}$ attains its norm asymptotically on $Y$ and $B_{X^*}$ is weak-* compact, the limit point $\varphi \in B_{X^*}$ satisfies $\varphi_{n_k}(x) \to \varphi(x)$ for every $x \in X$.
