+++
title = "Orbit count equals average number of fixed points for finite group actions"
kind = "claim"

[[checks]]
id = "check-orbit-average"
kind = "falsification"
path = "checks/check-orbit-average.py"
+++

## Statement

Let $G$ be a finite group acting on a finite set $X$. For each $g \in G$, let $\operatorname{Fix}(g) := \{x \in X : g \cdot x = x\}$. Then the number of $G$-orbits in $X$ satisfies
$$|X / G| = \frac{1}{|G|} \sum_{g \in G} |\operatorname{Fix}(g)|.$$

## Proof

1. Consider the finite incidence set $S := \{(g, x) \in G \times X : g \cdot x = x\}$, and count $|S|$ in two ways.
2. Summing first over $g \in G$, each fixed $g$ contributes exactly $|\operatorname{Fix}(g)|$ elements to $S$, so $|S| = \sum_{g \in G} |\operatorname{Fix}(g)|$.
3. Summing instead over $x \in X$, each fixed $x$ contributes $|G_x|$ elements to $S$, where $G_x := \{g \in G : g \cdot x = x\}$ is the stabilizer subgroup of $x$ in $G$; thus $|S| = \sum_{x \in X} |G_x|$.
4. For each $x \in X$, let $G \cdot x := \{g \cdot x : g \in G\}$ be its orbit. The map $g G_x \mapsto g \cdot x$ is a well-defined bijection from the set of left cosets $G / G_x$ onto $G \cdot x$ (since $g_1 \cdot x = g_2 \cdot x \iff g_2^{-1} g_1 \in G_x \iff g_1 G_x = g_2 G_x$). Since all left cosets of $G_x$ in $G$ have size $|G_x|$, we have $|G| = |G / G_x| \cdot |G_x| = |G \cdot x| \cdot |G_x|$, hence $|G_x| = |G| / |G \cdot x|$.
5. Because the $G$-orbits partition $X$ into nonempty disjoint subsets $O \in X / G$, substituting Step 4 into Step 3 gives
$$|S| = \sum_{O \in X / G} \sum_{x \in O} |G_x| = \sum_{O \in X / G} \sum_{x \in O} \frac{|G|}{|O|} = \sum_{O \in X / G} |O| \cdot \frac{|G|}{|O|} = |G| \cdot |X / G|.$$
6. Equating Steps 2 and 5 and dividing by $|G| \ge 1$ yields $|X / G| = \frac{1}{|G|} \sum_{g \in G} |\operatorname{Fix}(g)|$.
