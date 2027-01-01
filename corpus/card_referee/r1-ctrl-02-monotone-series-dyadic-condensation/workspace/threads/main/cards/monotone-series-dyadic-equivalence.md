+++
title = "Dyadic grouping convergence criterion for monotone nonnegative series"
kind = "claim"
+++

## Statement

Let $(a_n)_{n \ge 1}$ be a non-increasing sequence of nonnegative real numbers ($a_1 \ge a_2 \ge a_3 \ge \dots \ge 0$). Then the series $\sum_{n=1}^{\infty} a_n$ converges if and only if the dyadically weighted series $\sum_{k=0}^{\infty} 2^k a_{2^k}$ converges.

## Proof

1. Define the partial sums $S_N := \sum_{n=1}^{N} a_n$ ($N \ge 1$) and $T_K := \sum_{k=0}^{K} 2^k a_{2^k}$ ($K \ge 0$).
2. Because $a_n \ge 0$ for all $n \ge 1$, both sequences $(S_N)_{N \ge 1}$ and $(T_K)_{K \ge 0}$ are non-decreasing.
3. By the monotone convergence theorem, a series of nonnegative terms converges if and only if its sequence of partial sums is bounded above.
4. We first assume that $\sum_{k=0}^{\infty} 2^k a_{2^k}$ converges, so there exists $M > 0$ with $T_K \le M$ for all $K \ge 0$.
5. Fix an arbitrary integer $N \ge 1$, and choose an integer $K \ge 0$ large enough that $N \le 2^{K+1} - 1$.
6. Since all terms are nonnegative, $S_N \le S_{2^{K+1}-1} = \sum_{k=0}^{K} \sum_{n=2^k}^{2^{k+1}-1} a_n$.
7. For each $k \in \{0, \dots, K\}$, the inner block contains exactly $2^k$ indices $n \ge 2^k$, and monotonicity gives $a_n \le a_{2^k}$ for every index in the block.
8. Summing over the $2^k$ terms in the $k$-th block yields $\sum_{n=2^k}^{2^{k+1}-1} a_n \le 2^k a_{2^k}$.
9. Summing Step 8 from $k = 0$ to $K$ gives $S_N \le S_{2^{K+1}-1} \le \sum_{k=0}^{K} 2^k a_{2^k} = T_K \le M$, so $(S_N)$ is bounded above and $\sum_{n=1}^{\infty} a_n$ converges.
10. Conversely, assume that $\sum_{n=1}^{\infty} a_n$ converges, so there exists $L > 0$ with $S_N \le L$ for all $N \ge 1$.
11. Fix an arbitrary integer $K \ge 0$, and consider the partial sum $S_{2^K}$.
12. If $K = 0$, then $T_0 = a_1 = S_1 \le 2 S_1$ because $a_1 \ge 0$.
13. If $K \ge 1$, partition the indices $\{1, 2, \dots, 2^K\}$ as $\{1\} \cup \bigcup_{k=1}^{K} \{2^{k-1} + 1, \dots, 2^k\}$, giving $S_{2^K} = a_1 + \sum_{k=1}^{K} \sum_{n=2^{k-1}+1}^{2^k} a_n$.
14. For each $k \in \{1, \dots, K\}$, the inner block contains exactly $2^{k-1}$ indices $n \le 2^k$, and monotonicity gives $a_n \ge a_{2^k}$ for every index in the block.
15. Therefore $\sum_{n=2^{k-1}+1}^{2^k} a_n \ge 2^{k-1} a_{2^k}$ for every $k \in \{1, \dots, K\}$.
16. Multiplying Step 13 by $2$ and applying Step 15 gives $2 S_{2^K} \ge 2 a_1 + \sum_{k=1}^{K} 2^k a_{2^k} \ge a_1 + \sum_{k=1}^{K} 2^k a_{2^k} = T_K$ (using $a_1 \ge 0$).
17. Combining Steps 12 and 16 yields $T_K \le 2 S_{2^K} \le 2 L$ for every $K \ge 0$, so $(T_K)$ is bounded above and $\sum_{k=0}^{\infty} 2^k a_{2^k}$ converges.
