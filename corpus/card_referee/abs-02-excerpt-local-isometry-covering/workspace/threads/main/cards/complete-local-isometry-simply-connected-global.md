+++
title = "Global isometry criterion for local isometries into simply connected manifolds"
kind = "claim"
sources = ["ref-dg#riemannian-coverings"]
+++

## Statement

Let $(M, g_M)$ and $(N, g_N)$ be connected smooth Riemannian manifolds such that $(M, g_M)$ is geodesically complete and $N$ is simply connected. Let $f : M \to N$ be a smooth local isometry (a local diffeomorphism satisfying $f^* g_N = g_M$, in particular $\dim M = \dim N$). Then $f$ is a global Riemannian isometry (a diffeomorphism satisfying $f^* g_N = g_M$).

## Proof

1. By Theorem 4.3 of `ref-dg#riemannian-coverings`, because $(M, g_M)$ is geodesically complete, both $M$ and $N$ are connected, and $f : M \to N$ is a smooth local isometry, $f$ is a surjective smooth covering map.
2. Fix a basepoint $x_0 \in M$ and set $y_0 := f(x_0) \in N$. By Lemma 1.0 of `ref-dg#riemannian-coverings`, there is a bijection between the fiber $f^{-1}(y_0)$ and the coset set $\pi_1(N, y_0) / f_*(\pi_1(M, x_0))$.
3. Since $N$ is simply connected, $\pi_1(N, y_0)$ is trivial, so the coset set has cardinality $1$ and $|f^{-1}(y_0)| = 1$.
4. Again by Lemma 1.0 of `ref-dg#riemannian-coverings`, the fiber cardinality $y \mapsto |f^{-1}(y)|$ is constant on the connected manifold $N$, so $|f^{-1}(y)| = 1$ for every $y \in N$; hence $f$ is bijective.
5. Every smooth covering map is a local diffeomorphism (each evenly covered neighborhood $U \subseteq N$ admits smooth local inverses on the sheets of $f^{-1}(U)$). Since $f$ is a bijective local diffeomorphism, $f^{-1} : N \to M$ is smooth globally, so $f$ is a diffeomorphism. Combined with $f^* g_N = g_M$, $f$ is a global Riemannian isometry.
