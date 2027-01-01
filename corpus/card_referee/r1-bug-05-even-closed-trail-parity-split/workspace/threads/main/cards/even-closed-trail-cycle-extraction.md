+++
title = "Existence of an even cycle inside a simple graph with a positive even closed trail"
kind = "claim"

[[checks]]
id = "check-even-trail-small"
kind = "falsification"
path = "checks/check-even-trail-small.py"
desc = "Verify even closed trails imply even cycles across all simple graphs with n <= 4 and K_4..K_6"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph (no loops and no parallel edges). Suppose $G$ contains a closed trail of positive even length—that is, a sequence of vertices $(v_0, v_1, \dots, v_m)$ with $m \ge 2$ even, $v_m = v_0$, each $\{v_{t}, v_{t+1}\} \in E$, and all $m$ traversed edges pairwise distinct. Then $G$ contains a simple cycle of even length.

## Proof

1. Consider the nonempty set of all closed trails in $G$ of positive even length.
2. By the well-ordering principle on positive integers, choose a closed trail $W = (v_0, v_1, \dots, v_{2k})$ ($v_{2k} = v_0$) of minimum positive even length $2k$.
3. Note that $2k \neq 2$: if $2k = 2$, the two edges $\{v_0, v_1\}$ and $\{v_1, v_0\}$ would be identical, violating the distinct-edges condition of a trail.
4. Hence $2k \ge 4$.
5. If the $2k$ vertices $v_0, v_1, \dots, v_{2k-1}$ are pairwise distinct, then $W$ itself is a simple cycle of even length $2k$, and we are done.
6. Suppose instead that $v_0, v_1, \dots, v_{2k-1}$ are not all distinct.
7. Then there exist indices $0 \le i < j \le 2k - 1$ such that $v_i = v_j$.
8. Partition $W$ at the repeated vertex $v_i = v_j$ into two shorter closed walks.
9. Define $W_1 := (v_i, v_{i+1}, \dots, v_j)$, which is closed since $v_j = v_i$ and has length $\ell_1 := j - i$.
10. Define $W_2 := (v_0, \dots, v_i, v_{j+1}, \dots, v_{2k})$, which is closed since $v_{2k} = v_0$ and $v_i = v_j$ is adjacent to $v_{j+1}$, and has length $\ell_2 := 2k - (j - i)$.
11. Because $0 \le i < j \le 2k - 1$, both lengths satisfy $1 \le \ell_1 < 2k$ and $1 \le \ell_2 < 2k$, with $\ell_1 + \ell_2 = 2k$.
12. Moreover, the edge sets of $W_1$ and $W_2$ form a partition of the distinct edges of $W$, so both $W_1$ and $W_2$ are closed trails in $G$.
13. Now, because the sum $\ell_1 + \ell_2 = 2k$ is even, at least one of the two integers $\ell_1$ or $\ell_2$ must be even.
14. Let $W^*$ denote a choice among $W_1, W_2$ having even length $\ell^*$.
15. By Step 11, $\ell^*$ is a positive even integer strictly smaller than $2k$, and by Step 12, $W^*$ is a closed trail in $G$.
16. This contradicts the minimality of $2k$ in Step 2.
17. Therefore the assumption in Step 6 is impossible, so $W$ must be a simple cycle of even length in $G$.
