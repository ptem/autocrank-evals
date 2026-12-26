+++
title = "Summation by parts for complex sequences"
kind = "claim"
+++

## Statement

Let $\{a_n\}_{n \ge 0}$ and $\{b_n\}_{n \ge 0}$ be complex sequences, and put $A_n = \sum_{k=0}^n a_k$ for $n \ge 0$ with $A_{-1} = 0$.
Then for all integers $0 \le p \le q$, $\sum_{n=p}^q a_n b_n = \sum_{n=p}^{q-1} A_n (b_n - b_{n+1}) + A_q b_q - A_{p-1} b_p$.

## Proof

Substitute $a_n = A_n - A_{n-1}$ and telescope the boundary terms $A_q b_q - A_{p-1} b_p$.
