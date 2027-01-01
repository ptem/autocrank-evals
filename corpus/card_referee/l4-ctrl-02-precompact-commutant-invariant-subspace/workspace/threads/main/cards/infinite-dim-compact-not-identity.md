+++
title = "Closed unit ball non-compactness and eigenspace properness for compact operators"
kind = "lemma"
deps = ["precompact-operator-commutant-def"]
+++

## Statement

Let $X$ be a complex Banach space and let $K \in \mathcal{B}(X)$ be a compact operator.
1. For every proper closed subspace $Y \subsetneq X$ and every $\theta \in (0, 1)$, there exists a unit vector $u \in X$ ($\|u\| = 1$) with $\operatorname{dist}(u, Y) := \inf_{y \in Y} \|u - y\| \ge \theta$.
2. If $X$ is infinite-dimensional, then the closed unit ball $\overline{B(0, 1)} \subset X$ is not compact; consequently, for every nonzero scalar $\lambda \in \mathbb{C} \setminus \{0\}$, the eigenspace $\ker(K - \lambda I)$ is a proper closed subspace of $X$ ($\ker(K - \lambda I) \neq X$).

## Proof

1. For part (1), fix $x_0 \in X \setminus Y$; since $Y$ is closed, $d := \operatorname{dist}(x_0, Y) > 0$.
2. Because $d / \theta > d$, choose $y_0 \in Y$ with $\|x_0 - y_0\| \le d / \theta$, and set $u := \frac{x_0 - y_0}{\|x_0 - y_0\|}$.
3. Then $\|u\| = 1$, and for every $y \in Y$ we have $y_0 + \|x_0 - y_0\| y \in Y$, so $\|u - y\| = \frac{\|x_0 - (y_0 + \|x_0 - y_0\| y)\|}{\|x_0 - y_0\|} \ge \frac{d}{d/\theta} = \theta$, proving part (1).
4. For part (2), since $\dim X = \infty$, construct recursively a sequence $(u_n)_{n \ge 1}$ in $\overline{B(0, 1)}$ with $\|u_n\| = 1$ and $\operatorname{dist}(u_n, \operatorname{span}\{u_1, \dots, u_{n-1}\}) \ge 1/2$ via part (1) (every finite-dimensional subspace is closed and proper in $X$).
5. Then $\|u_m - u_n\| \ge 1/2$ for all $m \neq n$, so $(u_n)$ has no Cauchy subsequence and $\overline{B(0, 1)}$ is not compact.
6. If $\ker(K - \lambda I) = X$ for some $\lambda \neq 0$, then $K = \lambda I$, so $K(\overline{B(0, 1)}) = \overline{B(0, |\lambda|)}$ would have compact closure, forcing $\overline{B(0, 1)}$ to be compact, contradiction.
7. Because $K - \lambda I$ is bounded, $\ker(K - \lambda I)$ is closed, so $\ker(K - \lambda I) \subsetneq X$.
