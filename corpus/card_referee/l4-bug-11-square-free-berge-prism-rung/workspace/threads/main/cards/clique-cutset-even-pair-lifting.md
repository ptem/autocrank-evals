+++
title = "Lifting an even pair across a clique cutset"
kind = "claim"
deps = ["square-free-flat-prism-def"]
+++

## Statement

Let $G = (V, E)$ be a finite simple graph that admits a clique cutset $K \subset V$, so $V(G) = V_1 \cup V_2$ with $V_1 \cap V_2 = K$ (a clique), $V_1 \setminus K \neq \emptyset$, $V_2 \setminus K \neq \emptyset$, and no edges between $V_1 \setminus K$ and $V_2 \setminus K$. If $\{u, v\}$ is an even pair in the induced subgraph $G[V_1]$, then $\{u, v\}$ is also an even pair in $G$.

## Proof

1. Because $\{u, v\}$ is an even pair in $G[V_1]$, $u$ and $v$ are non-adjacent in $G[V_1]$ and hence non-adjacent in $G$ (since $G[V_1]$ is an induced subgraph).
2. Let $P = (x_0, x_1, \dots, x_\ell)$ be an arbitrary induced path in $G$ with endpoints $x_0 = u$ and $x_\ell = v$.
3. We claim that every vertex of $P$ lies in $V_1$.
4. Suppose for contradiction that $P$ contains at least one vertex in $V_2 \setminus K$.
5. Let $i \in \{1, \dots, \ell - 1\}$ be the smallest index such that $x_i \in V_2 \setminus K$, and let $j \in \{i, \dots, \ell - 1\}$ be the largest index such that $x_j \in V_2 \setminus K$ (noting $x_0 = u \in V_1$ and $x_\ell = v \in V_1$, so $1 \le i \le j \le \ell - 1$).
6. Because there are no edges between $V_1 \setminus K$ and $V_2 \setminus K$, the predecessor $x_{i-1} \in V_1$ (adjacent to $x_i \in V_2 \setminus K$) must belong to $K$.
7. Symmetrically, the successor $x_{j+1} \in V_1$ (adjacent to $x_j \in V_2 \setminus K$) must belong to $K$.
8. Notice that $(j + 1) - (i - 1) = j - i + 2 \ge 2$, so $x_{i-1}$ and $x_{j+1}$ are distinct non-consecutive vertices of the path $P$.
9. Since $K$ is a clique and both $x_{i-1}, x_{j+1} \in K$, the edge $x_{i-1} x_{j+1}$ exists in $G$, forming a chord of $P$ and contradicting that $P$ is an induced path in $G$.
10. Therefore $P$ lies entirely inside $G[V_1]$, so $P$ is an induced path in $G[V_1]$ between $u$ and $v$.
11. Because $\{u, v\}$ is an even pair in $G[V_1]$, the length $\ell$ of $P$ is even.
12. Hence every induced path in $G$ between $u$ and $v$ has even length, proving that $\{u, v\}$ is an even pair in $G$.
