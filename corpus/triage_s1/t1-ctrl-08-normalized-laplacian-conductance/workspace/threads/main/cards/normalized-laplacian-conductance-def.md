+++
title = "Normalized Laplacian and conductance of a graph without isolated vertices"
kind = "definition"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph on $n \ge 2$ vertices with $\deg(v) \ge 1$ for every $v \in V$. Let $A$ be its adjacency matrix, $D := \operatorname{diag}(\deg(v))_{v \in V}$, and let $0 = \mu_1 \le \mu_2 \le \dots \le \mu_n$ be the eigenvalues of the normalized Laplacian $\mathcal{L} := I - D^{-1/2} A D^{-1/2}$. Define $\operatorname{vol}(S) := \sum_{v \in S} \deg(v)$ and the conductance
$$\phi(G) := \min_{\substack{\emptyset \neq S \subsetneq V \\ \operatorname{vol}(S) \le \operatorname{vol}(V)/2}} \frac{|E(S, V \setminus S)|}{\operatorname{vol}(S)},$$
where $E(S, V \setminus S)$ is the set of edges with one endpoint in $S$ and the other in $V \setminus S$.
