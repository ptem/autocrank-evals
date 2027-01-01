+++
title = "Inductive lower bound on the planar crossing number of complete bipartite graphs"
kind = "claim"
sources = ["ref-gt#k3n-crossing"]
+++

## Statement

For all integers $m \ge 1$ and $n \ge 1$, the planar crossing number $\operatorname{cr}(K_{m, n})$ of the complete bipartite graph $K_{m, n}$ satisfies
$$\operatorname{cr}(K_{m, n}) \ge Z(m, n) := \left\lfloor \frac{m}{2} \right\rfloor \left\lfloor \frac{m - 1}{2} \right\rfloor \left\lfloor \frac{n}{2} \right\rfloor \left\lfloor \frac{n - 1}{2} \right\rfloor.$$

## Proof

1. Fix $n \ge 1$ and proceed by strong induction on $m \ge 1$. For $m \in \{1, 2\}$, $Z(m, n) = 0$ and the bound holds trivially. For $m = 3$, Proposition 1.1 of `ref-gt#k3n-crossing` gives $\operatorname{cr}(K_{3, n}) = \lfloor n/2 \rfloor \lfloor (n - 1)/2 \rfloor = Z(3, n)$.
2. Now let $m \ge 4$ and assume $\operatorname{cr}(K_{m-2, n}) \ge Z(m - 2, n)$. Let $D$ be a crossing-minimal good drawing of $K_{m, n}$ in $\mathbb{R}^2$ (so adjacent edges do not cross and any two edges cross at most once), with bipartition $A \sqcup B$ where $|A| = m$ and $|B| = n$.
3. Because $K_{2, n}$ is planar ($\operatorname{cr}(K_{2, n}) = 0$), the crossing-minimal drawing $D$ must contain two distinct vertices $u, v \in A$ whose incident stars $S_u$ and $S_v$ do not cross each other in $D$ (i.e., the induced subdrawing $D[\{u, v\} \cup B]$ is crossing-free).
4. Partition the crossings of $D$ into two disjoint classes: (a) crossings between two edges of the subdrawing $D' := D - \{u, v\} \cong K_{m-2, n}$, and (b) crossings involving at least one edge of $S_u \cup S_v$. Since $D$ is good and $S_u, S_v$ do not cross each other, every crossing in class (b) occurs between an edge of $S_u \cup S_v$ and an edge of $S_w$ for a unique vertex $w \in A \setminus \{u, v\}$.
5. For each $w \in A \setminus \{u, v\}$, the crossings between $S_w$ and $S_u \cup S_v$ are precisely all crossings in the induced subdrawing $D[\{u, v, w\} \cup B] \cong K_{3, n}$, of which there are at least $Z(3, n)$ by Proposition 1.1 of `ref-gt#k3n-crossing`. Summing over the $m - 2$ choices of $w$ and adding class (a) via the induction hypothesis yields
$$\operatorname{cr}(D) \ge Z(m - 2, n) + (m - 2) Z(3, n).$$
6. Finally, checking even ($m = 2k$) and odd ($m = 2k + 1$) cases directly shows $\lfloor m/2 \rfloor \lfloor (m-1)/2 \rfloor - \lfloor (m-2)/2 \rfloor \lfloor (m-3)/2 \rfloor = m - 2$, so $Z(m - 2, n) + (m - 2) Z(3, n) = Z(m, n)$, completing the induction.
