+++
title = "Equality of minimum vertex cover and maximum matching in r-partite r-uniform hypergraphs"
kind = "claim"
deps = ["hypergraph-lp-strong-duality", "tu-incidence-integrality"]
+++

## Statement

For every integer $r \ge 2$ and every finite $r$-partite $r$-uniform hypergraph $\mathcal{H} = (V, E)$ (meaning $V$ is partitioned into $r$ disjoint parts $V_1, \dots, V_r$ and every edge $e \in E$ intersects each part $V_i$ in exactly one vertex), the minimum size $\tau(\mathcal{H})$ of a vertex cover (a subset of $V$ intersecting every edge in $E$) equals the maximum size $\nu(\mathcal{H})$ of a matching (a collection of pairwise disjoint edges in $E$).

## Proof

1. Let $M \in \{0, 1\}^{|V| \times |E|}$ be the vertex-edge incidence matrix of $\mathcal{H}$, where rows are grouped into the $r$ disjoint color classes $V_1, \dots, V_r$ and every column has exactly one $1$ in each block $V_i$.
2. Because $r \ge 2$, every edge has size $r \ge 2$, so in particular every edge is nonempty and `hypergraph-lp-strong-duality` gives $\tau^*(\mathcal{H}) = \nu^*(\mathcal{H})$.
3. We verify that the incidence matrix $M$ is totally unimodular by checking the row-bipartition sign criterion: a $\{0, 1\}$-matrix $M$ is totally unimodular if and only if for every subset $R$ of its rows there is a partition $R = R_+ \sqcup R_-$ such that for every column $e$, $\left|\sum_{v \in R_+} M_{v, e} - \sum_{v \in R_-} M_{v, e}\right| \le 1$.
4. Fix any subset $R \subseteq V$ of rows, and let $R_i := R \cap V_i$ for $i = 1, \dots, r$.
5. Because every column $e \in E$ contains at most one $1$ in each part $V_i$, the block sum $s_i(e) := \sum_{v \in R_i} M_{v, e}$ lies in $\{0, 1\}$ for every $1 \le i \le r$.
6. Partition the active part indices $\{1, \dots, r\}$ into odd and even indices by setting $R_+ := \bigcup_{i \text{ odd}} R_i$ and $R_- := \bigcup_{i \text{ even}} R_i$.
7. Because the column sums $s_1(e), \dots, s_r(e) \in \{0, 1\}$ alternate between $R_+$ and $R_-$, the signed column sum $\sum_{v \in R_+} M_{v, e} - \sum_{v \in R_-} M_{v, e} = \sum_{i \text{ odd}} s_i(e) - \sum_{i \text{ even}} s_i(e)$ lies in $\{-1, 0, 1\}$ for every column $e \in E$.
8. Hence $M$ satisfies the row-bipartition criterion and is totally unimodular.
9. Invoking `tu-incidence-integrality` therefore gives $\tau(\mathcal{H}) = \nu(\mathcal{H})$.
