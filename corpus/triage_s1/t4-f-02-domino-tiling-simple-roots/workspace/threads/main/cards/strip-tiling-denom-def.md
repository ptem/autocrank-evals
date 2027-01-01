+++
title = "Strip-tiling characteristic parameters and denominator polynomial"
kind = "definition"
+++

## Statement

For an integer $k \ge 1$, set $\ell := \lfloor k / 2 \rfloor$. For each $j \in \{1, \dots, \ell\}$, define the real algebraic numbers
$$c_j := \cos\!\left(\frac{j \pi}{k + 1}\right) + \sqrt{1 + \cos^2\!\left(\frac{j \pi}{k + 1}\right)}, \qquad \bar{c}_j := \cos\!\left(\frac{j \pi}{k + 1}\right) - \sqrt{1 + \cos^2\!\left(\frac{j \pi}{k + 1}\right)}.$$
For each subset $S \subseteq \{1, \dots, \ell\}$, set $a_S := \left(\prod_{j \in S} c_j\right)\left(\prod_{j \notin S} \bar{c}_j\right)$, and define the polynomial $Q_k(x) := \prod_{S \subseteq \{1, \dots, \ell\}} (1 - a_S x)$ when $k$ is even, and $Q_k(x) := \prod_{S \subseteq \{1, \dots, \ell\}} (1 - a_S^2 x^2)$ when $k$ is odd.
