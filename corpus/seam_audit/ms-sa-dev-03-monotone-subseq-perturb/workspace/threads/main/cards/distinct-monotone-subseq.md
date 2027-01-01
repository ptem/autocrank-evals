+++
title = "Monotone Subsequences of Distinct Sequences"
kind = "claim"
deps = []
+++

## Statement
Let $r, s \ge 1$ be integers, and let $y_1, y_2, \dots, y_{rs+1}$ be pairwise distinct real numbers. Then the sequence contains either a strictly increasing subsequence of length $r + 1$ or a strictly decreasing subsequence of length $s + 1$.

## Proof
For each index $k \in \{1, \dots, rs + 1\}$, let $i_k$ be the maximum length of a strictly increasing subsequence ending at $y_k$, and let $d_k$ be the maximum length of a strictly decreasing subsequence ending at $y_k$. Suppose for contradiction that $i_k \le r$ and $d_k \le s$ for all $k$. Then there are at most $rs$ possible pairs $(i_k, d_k) \in \{1, \dots, r\} \times \{1, \dots, s\}$. By the pigeonhole principle, there exist indices $1 \le j < k \le rs + 1$ with $(i_j, d_j) = (i_k, d_k)$. Since $y_j \neq y_k$, either $y_j < y_k$ (in which case appending $y_k$ to a length-$i_j$ increasing subsequence ending at $y_j$ yields $i_k \ge i_j + 1$, contradiction) or $y_j > y_k$ (similarly yielding $d_k \ge d_j + 1$, contradiction).
