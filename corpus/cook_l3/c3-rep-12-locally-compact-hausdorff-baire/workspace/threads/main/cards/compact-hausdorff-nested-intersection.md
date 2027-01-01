+++
title = "Nonempty intersection of a nested sequence of nonempty compact sets in a Hausdorff space"
kind = "claim"
+++

## Statement

Let $X$ be a Hausdorff topological space, and let $K_1 \supseteq K_2 \supseteq K_3 \supseteq \dots$ be a decreasing sequence of nonempty compact subsets of $X$. Then $\bigcap_{n=1}^\infty K_n \neq \emptyset$.

## Proof

1. Because $X$ is Hausdorff, every compact subset $K_n \subseteq X$ is closed in $X$ (and in particular closed in the compact subspace $K_1$).
2. Suppose for contradiction that $\bigcap_{n=1}^\infty K_n = \emptyset$.
3. Then the open subsets $U_n := K_1 \setminus K_n$ ($n \ge 1$) of $K_1$ cover the compact space $K_1$.
4. Extracting a finite subcover $K_1 = U_{n_1} \cup \dots \cup U_{n_r}$ and setting $N := \max(n_1, \dots, n_r)$ yields $K_1 \subseteq K_1 \setminus K_N$, forcing $K_N = \emptyset$, contradicting that every $K_n$ is nonempty.
