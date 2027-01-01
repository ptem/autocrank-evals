+++
title = "Singular Submatrices From Non-Trees"
kind = "claim"
deps = []
+++

## Statement
Let $S \subseteq E$ be a subset of size $|S| = n - 1$, and let $B_0[S]$ denote the $(n - 1) \times (n - 1)$ submatrix of $B_0$ formed by the columns indexed by $S$. If the spanning subgraph $H = (V, S)$ is not a tree, then $\det(B_0[S]) = 0$.

## Proof
Since $H = (V, S)$ has $n$ vertices and $n - 1$ edges and is not a tree, $H$ is disconnected and therefore contains at least one cycle (a forest on $n$ vertices with $c \ge 2$ components has $n - c < n - 1$ edges). Choose a simple cycle $C = (u_0, e_1, u_1, \dots, e_k, u_k = u_0)$ in $H$ with edges $e_1, \dots, e_k \in S$. Define $w \in \mathbb{R}^S$ by setting $w_{e_j} = +1$ if the fixed orientation of $e_j$ agrees with the traversal $u_{j-1} \to u_j$, $w_{e_j} = -1$ if it opposes the traversal, and $w_e = 0$ for $e \in S \setminus E(C)$. For every vertex $v \in V$, the $v$-th entry of $B[S]w$ receives $+1$ and $-1$ canceling at each visit to $v$ on $C$ (and $0$ if $v \notin C$), so $B[S]w = 0$. Deleting the $n$-th row yields $B_0[S]w = 0$ with $w \neq 0$, hence $\det(B_0[S]) = 0$.
