+++
title = "Transfinite hierarchy of measurable subsets of a metric space"
kind = "definition"
+++

## Statement

Let $Z$ be a metric space. The $\sigma$-algebra $\mathcal{B}(Z)$ is the smallest $\sigma$-algebra of subsets of $Z$ containing all closed subsets of $Z$.
Define families $\mathbf{\Pi}^0_\alpha(Z)$ and $\mathbf{\Sigma}^0_\alpha(Z)$ for countable ordinals $1 \le \alpha < \omega_1$ by transfinite recursion:
- $\mathbf{\Pi}^0_1(Z)$ is the collection of all closed subsets of $Z$, and $\mathbf{\Sigma}^0_1(Z)$ is the collection of all open subsets of $Z$.
- For $1 < \alpha < \omega_1$, $\mathbf{\Sigma}^0_\alpha(Z)$ consists of all countable unions $\bigcup_{n=1}^\infty E_n$ with each $E_n \in \bigcup_{1 \le \beta < \alpha} \mathbf{\Pi}^0_\beta(Z)$, and $\mathbf{\Pi}^0_\alpha(Z)$ consists of all countable intersections $\bigcap_{n=1}^\infty E_n$ with each $E_n \in \bigcup_{1 \le \beta < \alpha} \mathbf{\Sigma}^0_\beta(Z)$.
Note that in every metric space, every open set $U$ is a countable union of closed sets ($U = \bigcup_{n=1}^\infty \{z \in Z : \operatorname{dist}(z, Z \setminus U) \ge 1/n\}$ when $U \neq Z$), so $\mathbf{\Sigma}^0_1(Z) \subseteq \mathbf{\Sigma}^0_2(Z)$ and by transfinite induction $\mathbf{\Pi}^0_\beta(Z) \cup \mathbf{\Sigma}^0_\beta(Z) \subseteq \mathbf{\Pi}^0_\alpha(Z) \cap \mathbf{\Sigma}^0_\alpha(Z)$ whenever $\beta < \alpha$. Moreover, $\mathcal{B}(Z) = \bigcup_{1 \le \alpha < \omega_1} \mathbf{\Pi}^0_\alpha(Z) = \bigcup_{1 \le \alpha < \omega_1} \mathbf{\Sigma}^0_\alpha(Z)$ because the union over $\alpha < \omega_1$ contains all closed sets and is closed under complements (by induction, $E \in \mathbf{\Pi}^0_\alpha \iff Z \setminus E \in \mathbf{\Sigma}^0_\alpha$) and countable unions (every countable set of countable ordinals has a countable strict upper bound in $\omega_1$).
For metric spaces $X, Y$, let $\pi_X : X \times Y \to X$ be the first-coordinate projection $\pi_X(x, y) := x$, and for $E \subseteq X \times Y$ and $x \in X$, define the vertical section $E^x := \{y \in Y : (x, y) \in E\}$.
