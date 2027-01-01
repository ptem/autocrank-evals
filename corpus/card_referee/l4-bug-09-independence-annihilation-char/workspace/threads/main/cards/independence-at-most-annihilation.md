+++
title = "Upper bound on independence number by degree-sum annihilation number"
kind = "lemma"
deps = ["degree-annihilation-critical-def"]
+++

## Statement

For every finite simple graph $G = (V, E)$, one has $\alpha'(G) \le \alpha(G) \le a(G)$ and $a(G) \ge \lfloor |V|/2 \rfloor$.

## Proof

1. Since every critical independent set is an independent set, $\alpha'(G) \le \alpha(G)$ holds by definition.
2. Let $I \subseteq V$ be an independent set of size $k := |I|$.
3. Because $I$ is independent, every edge of $G$ has at most one endpoint in $I$, so the sets of edges incident to distinct vertices $v \in I$ are pairwise disjoint subsets of $E$.
4. Hence $\sum_{v \in I} \deg_G(v) \le |E| = m$.
5. On the other hand, because $d_1 \le d_2 \le \dots \le d_n$ is the sorted degree sequence of $G$, the sum of the degrees of any $k$ vertices is at least the sum of the $k$ smallest degrees: $\sum_{i=1}^k d_i \le \sum_{v \in I} \deg_G(v) \le m$.
6. By definition of $a(G)$, this implies $k \le a(G)$, and taking the maximum over all independent sets $I$ yields $\alpha(G) \le a(G)$.
7. Finally, let $q := \lfloor n/2 \rfloor$, so $n - q = \lceil n/2 \rceil \ge q$.
8. Since $d_1 \le \dots \le d_q \le d_{q+1} \le \dots \le d_n$, comparing term-by-term gives $\sum_{i=1}^q d_i \le \sum_{i=q+1}^{2q} d_i \le \sum_{i=q+1}^n d_i$.
9. Adding $\sum_{i=1}^q d_i$ to both sides yields $2 \sum_{i=1}^q d_i \le \sum_{i=1}^n d_i = 2m$, so $\sum_{i=1}^q d_i \le m$ and hence $a(G) \ge q = \lfloor n/2 \rfloor$.
