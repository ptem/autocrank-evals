+++
title = "Compact subsets are closed"
kind = "claim"
+++

## Statement

Let $X$ be a topological space and let $K \subseteq X$ be a compact subset. Then $K$ is closed in $X$.

## Proof

We show that the complement $X \setminus K$ is open in $X$. Fix any point $x \in X \setminus K$.
For every point $y \in K$, since $x \neq y$, choose disjoint open neighborhoods $U_y$ of $x$ and $V_y$ of $y$ in $X$.
The collection $\{V_y : y \in K\}$ forms an open cover of $K$. Since $K$ is compact, there exist finitely many points $y_1, \dots, y_n \in K$ such that $K \subseteq \bigcup_{i=1}^n V_{y_i}$.
Let $U = \bigcap_{i=1}^n U_{y_i}$. Then $U$ is an open neighborhood of $x$ disjoint from $\bigcup_{i=1}^n V_{y_i}$, and hence $U \subseteq X \setminus K$.
Since $x \in X \setminus K$ was arbitrary, $X \setminus K$ is open, so $K$ is closed in $X$.
