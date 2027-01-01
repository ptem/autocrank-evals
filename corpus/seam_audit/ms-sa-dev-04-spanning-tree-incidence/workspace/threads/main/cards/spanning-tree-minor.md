+++
title = "Spanning-Tree Count via Principal Minors"
kind = "claim"
deps = ["main/cycle-zero-det", "main/tree-unimodular-det"]
+++

## Statement
Let $L_0$ be the $(n - 1) \times (n - 1)$ principal submatrix obtained from the combinatorial difference matrix $L = D - A$ of $G$ by deleting the $n$-th row and $n$-th column. Then $\det(L_0)$ equals the number $\tau(G)$ of spanning trees of $G$.

## Proof
By the Section~1 factorization $L = B B^T$, deleting row $n$ of $B$ yields $L_0 = B_0 B_0^T$, where $B_0$ has dimensions $(n - 1) \times m$. Since $G$ is connected, $m \ge n - 1$, so the rectangular determinant product identity applies and yields
\[
\det(L_0) = \det(B_0 B_0^T) = \sum_{\substack{S \subseteq E \\ |S| = n - 1}} \det(B_0[S]) \det(B_0[S]^T) = \sum_{\substack{S \subseteq E \\ |S| = n - 1}} (\det B_0[S])^2.
\]
By Lemma~\ref{lemma:cycle-zero-det}, each non-tree subset $S$ contributes $0$. By Lemma~\ref{lemma:tree-unimodular-det}, each spanning tree $S$ contributes $(\pm 1)^2 = 1$. Summing over all $(n - 1)$-edge subsets gives $\det(L_0) = \tau(G)$.
