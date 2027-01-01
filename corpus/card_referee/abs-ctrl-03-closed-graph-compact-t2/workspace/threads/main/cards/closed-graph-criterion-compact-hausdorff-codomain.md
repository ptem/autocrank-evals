+++
title = "Continuity equivalence with closed graph for maps into compact Hausdorff spaces"
kind = "claim"
sources = ["ref-top#compact-proj"]
+++

## Statement

Let $X$ be an arbitrary topological space, let $Y$ be a compact Hausdorff space, and let $f : X \to Y$ be a function. Then $f$ is continuous if and only if its graph $\Gamma_f := \{(x, f(x)) : x \in X\}$ is a closed subset of $X \times Y$ (equipped with the product topology).

## Proof

1. ($\Rightarrow$) Assume $f : X \to Y$ is continuous. To prove $\Gamma_f$ is closed in $X \times Y$, we show $(X \times Y) \setminus \Gamma_f$ is open. Let $(x_0, y_0) \in (X \times Y) \setminus \Gamma_f$; then $y_0 \ne f(x_0)$ in $Y$.
2. Because $Y$ is Hausdorff, there exist disjoint open neighborhoods $V \ni f(x_0)$ and $W \ni y_0$ in $Y$. By continuity of $f$, $U := f^{-1}(V)$ is an open neighborhood of $x_0$ in $X$.
3. Then $U \times W$ is an open neighborhood of $(x_0, y_0)$ in $X \times Y$. For any $(x, y) \in U \times W$, we have $f(x) \in V$ and $y \in W$; since $V \cap W = \emptyset$, $y \ne f(x)$, so $(x, y) \notin \Gamma_f$. Hence $U \times W \subseteq (X \times Y) \setminus \Gamma_f$, proving $\Gamma_f$ is closed.
4. ($\Leftarrow$) Conversely, assume $\Gamma_f$ is closed in $X \times Y$. To prove $f$ is continuous, let $K \subseteq Y$ be any closed subset; it suffices to prove that $f^{-1}(K)$ is closed in $X$.
5. Observe that for any $x \in X$, $x \in f^{-1}(K) \iff f(x) \in K \iff (x, f(x)) \in \Gamma_f \cap (X \times K)$ iff $x \in \pi_X(\Gamma_f \cap (X \times K))$, where $\pi_X : X \times Y \to X$ is the first projection. Thus $f^{-1}(K) = \pi_X(C)$, where $C := \Gamma_f \cap (X \times K)$.
6. Since $K$ is closed in $Y$, $X \times K = \pi_Y^{-1}(K)$ is closed in $X \times Y$; hence $C$ is closed in $X \times Y$ as the intersection of two closed sets. Because $Y$ is compact, Lemma 1.0 of `ref-top#compact-proj` shows that $\pi_X$ is a closed map, so $f^{-1}(K) = \pi_X(C)$ is closed in $X$. Therefore $f$ is continuous.
