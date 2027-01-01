+++
title = "Unique non-consecutive representation in the additive sequence u_k = u_{k-1} + u_{k-2}"
kind = "claim"
+++

## Statement

Define the integer sequence $(u_k)_{k \ge 1}$ by $u_1 := 1$, $u_2 := 2$, and $u_k := u_{k-1} + u_{k-2}$ for all $k \ge 3$. Then every integer $n \ge 1$ can be written uniquely as a sum $n = \sum_{i=1}^{r} u_{k_i}$ with $r \ge 1$, indices $1 \le k_1 < k_2 < \dots < k_r$, and $k_{i+1} \ge k_i + 2$ for every $1 \le i < r$.

## Proof

1. Observe first that $(u_k)_{k \ge 1}$ is strictly increasing ($u_1 = 1 < u_2 = 2 < u_3 = 3 < \dots$) and unbounded since $u_k \ge k$ for all $k \ge 1$.
2. We prove existence of a non-consecutive representation by strong induction on $n \ge 1$.
3. Base case $n = 1$: the single-term sum $1 = u_1$ satisfies all index conditions.
4. Inductive step for existence: let $n \ge 2$ and assume every integer $m$ with $1 \le m < n$ has a non-consecutive representation.
5. Since $(u_k)$ is strictly increasing and unbounded with $u_1 = 1 < n$, let $k \ge 2$ be the unique index such that $u_k \le n < u_{k+1}$.
6. If $n = u_k$, then $n = u_k$ is already a valid single-term representation.
7. Otherwise $m := n - u_k$ satisfies $1 \le m < u_{k+1} - u_k = u_{k-1}$ (using $u_{k+1} = u_k + u_{k-1}$, valid for $k \ge 2$).
8. By the strong induction hypothesis, write $m = \sum_{i=1}^{s} u_{j_i}$ with $1 \le j_1 < \dots < j_s$ and $j_{i+1} \ge j_i + 2$.
9. Because $u_{j_s} \le m < u_{k-1}$ and $(u_t)$ is strictly increasing, we must have $j_s \le k - 2$, so $k \ge j_s + 2$.
10. Appending $u_k$ gives $n = u_{j_1} + \dots + u_{j_s} + u_k$, a valid non-consecutive representation of $n$, completing existence.
11. For uniqueness, we first prove an upper-bound lemma by strong induction on $M \ge 1$: every non-consecutive sum $S = \sum_{i=1}^{r} u_{k_i}$ with largest index $k_r \le M$ satisfies $S < u_{M+1}$.
12. Base case $M = 1$: the only such sum is $S = u_1 = 1 < 2 = u_2$.
13. Base case $M = 2$: the non-consecutive constraint allows only $S = u_1 = 1$ or $S = u_2 = 2$, both strictly smaller than $3 = u_3$.
14. Inductive step for the lemma ($M \ge 3$): assume the bound holds for all $1 \le M' < M$, and let $S = \sum_{i=1}^{r} u_{k_i}$ have $k_r \le M$.
15. If $k_r \le M - 1$, the hypothesis at $M' = M - 1$ gives $S < u_M < u_{M+1}$; if $k_r = M$ and $r = 1$, then $S = u_M < u_{M+1}$.
16. If $k_r = M$ and $r \ge 2$, then $k_{r-1} \le M - 2$ (and $M - 2 \ge 1$), so the hypothesis at $M' = M - 2$ gives $\sum_{i=1}^{r-1} u_{k_i} < u_{M-1}$, whence $S < u_{M-1} + u_M = u_{M+1}$, proving the lemma.
17. Now suppose for contradiction that some $n \ge 1$ admits two distinct non-consecutive representations $\sum_{i=1}^{r} u_{k_i} = \sum_{j=1}^{s} u_{\ell_j}$.
18. Canceling all terms appearing in both sums leaves two distinct, nonempty non-consecutive sums with equal total $T > 0$ and disjoint index sets, hence unequal largest indices; assume without loss of generality that the larger top index is $M := k'_a > \ell'_b$.
19. Then $T \ge u_M$, whereas the second sum has all indices $\le \ell'_b \le M - 1$, so the upper-bound lemma (Step 11) forces $T < u_M$, a contradiction.
20. Therefore the non-consecutive representation of every integer $n \ge 1$ is unique.
