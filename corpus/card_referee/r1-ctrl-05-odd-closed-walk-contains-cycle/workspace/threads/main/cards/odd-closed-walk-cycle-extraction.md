+++
title = "Existence of an odd cycle inside a simple graph with an odd closed walk"
kind = "claim"

[[checks]]
id = "check-odd-walk-small"
kind = "falsification"
path = "checks/check-odd-walk-small.py"
desc = "Exhaustively verify odd closed walk <=> odd cycle across all simple graphs on n <= 5"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph (no loops and no parallel edges). Suppose $G$ contains a closed walk of odd length—that is, a sequence of vertices $(v_0, v_1, \dots, v_\ell)$ with $\ell \ge 1$ odd, $v_\ell = v_0$, and $\{v_t, v_{t+1}\} \in E$ for every $0 \le t < \ell$. Then $G$ contains a simple cycle of odd length.

## Proof

1. Consider the nonempty set of all closed walks in $G$ of odd length.
2. By the well-ordering principle on positive integers, choose a closed walk $W = (v_0, v_1, \dots, v_\ell)$ ($v_\ell = v_0$) of minimum odd length $\ell$.
3. Note that $\ell \neq 1$: a closed walk of length $1$ would require an edge $\{v_0, v_0\}$, which is impossible because $G$ is a simple graph with no loops.
4. Hence $\ell \ge 3$.
5. If the $\ell$ vertices $v_0, v_1, \dots, v_{\ell - 1}$ are pairwise distinct, then $W$ itself is a simple cycle of odd length $\ell$, and we are done.
6. Suppose instead that $v_0, v_1, \dots, v_{\ell - 1}$ are not all distinct.
7. Then there exist indices $0 \le i < j \le \ell - 1$ such that $v_i = v_j$.
8. Partition $W$ at the repeated vertex $v_i = v_j$ into two shorter closed walks.
9. Define $W_1 := (v_i, v_{i+1}, \dots, v_j)$, which is closed since $v_j = v_i$ and has length $\ell_1 := j - i$.
10. Define $W_2 := (v_0, \dots, v_i, v_{j+1}, \dots, v_\ell)$, which is closed since $v_\ell = v_0$ and $v_i = v_j$ is adjacent to $v_{j+1}$, and has length $\ell_2 := \ell - (j - i)$.
11. Because $0 \le i < j \le \ell - 1$, both lengths satisfy $1 \le \ell_1 < \ell$ and $1 \le \ell_2 < \ell$, with $\ell_1 + \ell_2 = \ell$.
12. Moreover, every consecutive vertex pair in $W_1$ and in $W_2$ is an edge of $W$ (hence of $G$), so both $W_1$ and $W_2$ are valid closed walks in $G$.
13. Now, because the sum $\ell_1 + \ell_2 = \ell$ is odd, the two integers $\ell_1$ and $\ell_2$ cannot have the same parity: one must be even and the other must be odd.
14. Let $W^*$ denote the unique walk among $W_1, W_2$ whose length $\ell^*$ is odd.
15. By Step 11, $\ell^*$ is a positive odd integer strictly smaller than $\ell$, and by Step 12, $W^*$ is a closed walk in $G$.
16. This contradicts the minimality of $\ell$ in Step 2.
17. Therefore the assumption in Step 6 is impossible, so $W$ must be a simple cycle of odd length in $G$.
