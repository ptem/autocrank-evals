+++
title = "Continuous lifting and nullhomotopy of circle maps on simply connected planar compacta"
kind = "claim"
deps = ["covering-lifting-criterion", "circle-universal-cover-nullhomotopy"]
+++

## Statement

Let $Y \subseteq \mathbb{R}^2$ be a compact, path-connected subspace (equipped with the subspace topology from $\mathbb{R}^2$) whose fundamental group is trivial, $\pi_1(Y, y_0) = \{0\}$.
Then every continuous map $f : Y \to S^1$ admits a continuous lift $\tilde{f} : Y \to \mathbb{R}$ satisfying $e^{2\pi i \tilde{f}(y)} = f(y)$ for all $y \in Y$, and hence $f$ is nullhomotopic.

## Proof

1. Fix a basepoint $y_0 \in Y$ and set $x_0 := f(y_0) \in S^1$.
2. By `circle-universal-cover-nullhomotopy`, the exponential map $p : \mathbb{R} \to S^1$, $p(t) = e^{2\pi i t}$, is a covering map and is surjective.
3. Choose a point $\tilde{x}_0 \in \mathbb{R}$ such that $p(\tilde{x}_0) = x_0$.
4. Since $\mathbb{R}$ is contractible, translating by $\tilde{x}_0$ shows $\pi_1(\mathbb{R}, \tilde{x}_0) \cong \pi_1(\mathbb{R}, 0) = \{0\}$ by `circle-universal-cover-nullhomotopy`.
5. Consider the induced group homomorphism on fundamental groups $f_* : \pi_1(Y, y_0) \to \pi_1(S^1, x_0)$.
6. By hypothesis, $\pi_1(Y, y_0) = \{0\}$, so its image is the trivial subgroup: $f_*(\pi_1(Y, y_0)) = \{0\}$.
7. Since $p_*(\pi_1(\mathbb{R}, \tilde{x}_0)) = \{0\}$ as well, the algebraic lifting condition $f_*(\pi_1(Y, y_0)) \subseteq p_*(\pi_1(\mathbb{R}, \tilde{x}_0))$ holds identically.
8. Note that a candidate lift $\tilde{f} : Y \to \mathbb{R}$ is algebraically well defined as a set-theoretic function via path lifting.
9. For any $y \in Y$, since $Y$ is path-connected, choose a continuous path $\gamma : [0, 1] \to Y$ with $\gamma(0) = y_0$ and $\gamma(1) = y$.
10. By unique path lifting for the covering map $p$, there is a unique continuous path $\widetilde{f \circ \gamma} : [0, 1] \to \mathbb{R}$ starting at $\tilde{x}_0$ with $p \circ \widetilde{f \circ \gamma} = f \circ \gamma$; define $\tilde{f}(y) := \widetilde{f \circ \gamma}(1)$.
11. If $\gamma'$ is another path in $Y$ from $y_0$ to $y$, then the concatenated loop $\gamma * \overline{\gamma'}$ represents an element of $\pi_1(Y, y_0) = \{0\}$, hence is path-homotopic to the constant loop at $y_0$.
12. By homotopy lifting for $p$, the lifts of $f \circ \gamma$ and $f \circ \gamma'$ starting at $\tilde{x}_0$ have the same endpoint, so $\tilde{f}(y)$ is independent of the choice of path $\gamma$ and satisfies $p(\tilde{f}(y)) = f(y)$ for all $y \in Y$.
13. To verify continuity of $\tilde{f}$ on $Y$, appeal to the topological lifting criterion `covering-lifting-criterion`.
14. Note that $Y$ is a compact metric space (as a closed bounded subset of the Euclidean plane $\mathbb{R}^2$), and $Y$ is path-connected by hypothesis.
15. Since $\mathbb{R}^2$ is locally Euclidean (every open ball in $\mathbb{R}^2$ is convex and hence path-connected) and $Y$ carries the subspace topology induced from $\mathbb{R}^2$, applying `covering-lifting-criterion` to $f : (Y, y_0) \to (S^1, x_0)$ and the covering $p : (\mathbb{R}, \tilde{x}_0) \to (S^1, x_0)$ yields a continuous lift $\tilde{f} : (Y, y_0) \to (\mathbb{R}, \tilde{x}_0)$ with $p \circ \tilde{f} = f$.
16. By uniqueness of lifts for connected domains (since $\tilde{f}(y_0) = \tilde{x}_0$), this continuous lift coincides with the path-lifted function constructed in steps 9-12.
17. Explicitly, $e^{2\pi i \tilde{f}(y)} = p(\tilde{f}(y)) = f(y)$ for every $y \in Y$.
18. Finally, applying the second assertion of `circle-universal-cover-nullhomotopy` to $f : Y \to S^1$ and its continuous lift $\tilde{f} : Y \to \mathbb{R}$ defines the homotopy $H(y, s) := p((1 - s)\tilde{f}(y))$ from $f$ to the constant map $1$.
19. Thus $f$ admits a continuous lift to $\mathbb{R}$ and is nullhomotopic.
