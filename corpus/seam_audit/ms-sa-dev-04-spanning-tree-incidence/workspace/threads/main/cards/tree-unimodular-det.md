+++
title = "Unimodularity of Tree Submatrices"
kind = "claim"
deps = []
+++

## Statement
Let $S \subseteq E$ have size $|S| = n - 1$. If $T = (V, S)$ is a spanning tree of $G$, then $\det(B_0[S]) \in \{+1, -1\}$.

## Proof
We proceed by induction on $n \ge 2$. When $n = 2$, $T$ has one edge joining $v_1$ and $v_2$, so $B_0[S]$ is the $1 \times 1$ matrix $[\pm 1]$ with determinant $\pm 1$. Assume $n \ge 3$ and the result holds for trees on $n - 1$ vertices. Every tree on $n \ge 2$ vertices has at least two vertices of degree $1$, so there exists a leaf $v_i \neq v_n$ of $T$ incident to a unique edge $e \in S$. In $B_0[S]$, the row indexed by $v_i$ has a single nonzero entry, equal to $\pm 1$ in column $e$. Expanding $\det(B_0[S])$ along row $v_i$ gives $\det(B_0[S]) = \pm \det(B'_0[S \setminus \{e\}])$, where $B'_0[S \setminus \{e\}]$ is the reduced incidence matrix of the spanning tree $T - v_i$ on $V \setminus \{v_i\}$ with root row $v_n$ still deleted. By the induction hypothesis, $\det(B'_0[S \setminus \{e\}]) = \pm 1$, hence $\det(B_0[S]) \in \{+1, -1\}$.
