+++
title = "Preimage Sweeping-Set Recursion"
kind = "claim"
deps = []
+++

## Statement
Define $B_0 := A$ and $B_k := T^{-k}(A) \setminus \bigcup_{j=0}^{k-1} T^{-j}(A)$ for $k \ge 1$. Then the sets $\{B_k\}_{k \ge 0}$ are pairwise disjoint with union $U_A := \bigcup_{k=0}^\infty T^{-k}(A)$, and for every $k \ge 1$ we have $T^{-1}(B_{k-1}) = A_k \sqcup B_k$, whence $\mu(B_k) = \mu(B_{k-1}) - \mu(A_k)$.

## Proof
For $x \in X$, $T(x) \in B_{k-1}$ means the smallest $j \ge 0$ with $T^{j+1}(x) \in A$ is $j = k - 1$, i.e., the smallest $m \ge 1$ with $T^m(x) \in A$ is $m = k$. Splitting by $x \in A$ vs. $x \notin A$ gives $T^{-1}(B_{k-1}) = A_k \sqcup B_k$, and $\mu(T^{-1}(B_{k-1})) = \mu(B_{k-1})$ gives the recursion.
