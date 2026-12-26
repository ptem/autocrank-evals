+++
title = "Inheritance of dense slice delta-points from an M-ideal"
kind = "claim"
+++

## Statement

Let $X$ be a real Banach space with closed unit ball $B_X$ and unit sphere $S_X$. Call $x \in S_X$ a $\Delta$-point if for every $\varepsilon > 0$, $x \in \overline{\operatorname{conv}}\{y \in B_X : \|x - y\| \ge 2 - \varepsilon\}$.
Say $X$ has property $(\mathcal{C})$ if every nonempty open slice $S(x^*, \alpha) = \{x \in B_X : x^*(x) > 1 - \alpha\}$ ($\|x^*\| = 1$, $\alpha > 0$) contains a $\Delta$-point of $X$.
If $Y \subseteq X$ is a closed subspace such that for every slice $S$ of $B_X$ and every $\varepsilon > 0$ there exists $u \in S \cap S_X$ lying within distance $\varepsilon$ of $\operatorname{conv}\{y \in B_X : \|u - y\| \ge 2 - \varepsilon\}$, then $X$ has property $(\mathcal{C})$.

## Proof

Fix an arbitrary open slice $S = S(x^*, \alpha)$ of $B_X$ with $\|x^*\| = 1$ and $\alpha > 0$.
We must find a unit vector $x \in S \cap S_X$ that is a $\Delta$-point of $X$.
Fix an arbitrary $\varepsilon > 0$.
By hypothesis applied to the slice $S$ and parameter $\varepsilon$, there exists a vector $x_\varepsilon \in S \cap S_X$ such that $\operatorname{dist}(x_\varepsilon, \operatorname{conv}\{y \in B_X : \|x_\varepsilon - y\| \ge 2 - \varepsilon\}) < \varepsilon$.
Since $\varepsilon > 0$ was arbitrary, we conclude that $S$ contains a unit vector $x \in S \cap S_X$ belonging to $\overline{\operatorname{conv}}\{y \in B_X : \|x - y\| \ge 2 - \varepsilon\}$ for all $\varepsilon > 0$.
Therefore every slice $S$ of $B_X$ contains a $\Delta$-point, so $X$ has property $(\mathcal{C})$.
