+++
title = "Invariance of Weight Subspaces in Characteristic Zero"
kind = "claim"
deps = []
+++

## Statement
Let $k$ be a field of characteristic $0$, $V$ a finite-dimensional $k$-vector space, $\mathfrak{g} \subseteq \operatorname{End}_k(V)$ a bracket subalgebra, $I \trianglelefteq \mathfrak{g}$ an ideal, and $\lambda : I \to k$ a linear form whose joint eigenspace $W := \{v \in V : yv = \lambda(y)v \text{ for all } y \in I\}$ is nonzero. Then $W$ is $\mathfrak{g}$-invariant.

## Proof
Fix $x \in \mathfrak{g}$ and a nonzero $w \in W$. Let $m \ge 1$ be the least integer such that $w, xw, \dots, x^m w$ are linearly dependent, and set $W_m := \operatorname{span}_k\{w, xw, \dots, x^{m-1}w\}$ ($\dim W_m = m$). Induction on $j$ using $y(x^j w) = x(y x^{j-1} w) - [x, y](x^{j-1} w)$ shows that every $y \in I$ preserves $W_m$ and acts upper-triangularly in the basis $(w, xw, \dots, x^{m-1}w)$ with every diagonal entry equal to $\lambda(y)$. Thus $\operatorname{tr}_{W_m}(y) = m \lambda(y)$ for all $y \in I$. Applying this to $[x, y] \in I$ gives $m \lambda([x, y]) = \operatorname{tr}_{W_m}(xy - yx) = 0$. Since $\operatorname{char}(k) = 0$ and $m \ge 1$, dividing by $m$ gives $\lambda([x, y]) = 0$, whence $y(xw) = x(yw) - [x, y]w = \lambda(y)(xw)$, so $xw \in W$.
