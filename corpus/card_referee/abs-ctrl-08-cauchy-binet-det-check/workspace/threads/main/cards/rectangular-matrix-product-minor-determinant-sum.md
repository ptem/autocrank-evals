+++
title = "Determinant of a rectangular matrix product as a sum of products of maximal minors"
kind = "claim"
deps = ["comm-ring-determinant"]

[[checks]]
id = "check-minor-det-expansion"
kind = "sanity"
path = "checks/check-minor-det-expansion.py"
+++

## Statement

Let $R$ be a commutative ring with $1$, let $1 \le m \le n$ be integers, and let $A \in R^{m \times n}$ and $B \in R^{n \times m}$. For each $m$-element subset $S = \{s_1 < s_2 < \dots < s_m\} \subseteq \{1, \dots, n\}$, let $A_{[m], S} \in R^{m \times m}$ denote the submatrix formed by columns $s_1, \dots, s_m$ of $A$, and let $B_{S, [m]} \in R^{m \times m}$ denote the submatrix formed by rows $s_1, \dots, s_m$ of $B$. Then
$$\det(A B) = \sum_{S \in \binom{[n]}{m}} \det(A_{[m], S}) \det(B_{S, [m]}).$$

## Proof

1. Denote the columns of $A$ by $a_1, \dots, a_n \in R^m$. For each $j \in \{1, \dots, m\}$, the $j$-th column of the $m \times m$ product matrix $A B$ is the $R$-linear combination $(A B)_{:, j} = \sum_{k=1}^n B_{k, j} a_k$.
2. By $R$-multilinearity of $\det$ in the $m$ columns (`comm-ring-determinant`), expanding each column gives
   $$\det(A B) = \sum_{(k_1, \dots, k_m) \in [n]^m} \left(\prod_{j=1}^m B_{k_j, j}\right) \det(a_{k_1}, \dots, a_{k_m}).$$
3. By the alternating property of $\det$ (`comm-ring-determinant`), any $m$-tuple $(k_1, \dots, k_m)$ having a repeated entry $k_a = k_b$ ($a \ne b$) yields $\det(a_{k_1}, \dots, a_{k_m}) = 0$. Thus the sum may be restricted to injective $m$-tuples $(k_1, \dots, k_m)$.
4. Every injective $m$-tuple $(k_1, \dots, k_m) \in [n]^m$ uniquely determines its image $m$-element subset $S = \{s_1 < s_2 < \dots < s_m\} \in \binom{[n]}{m}$ and a unique permutation $\pi \in S_m$ such that $k_j = s_{\pi(j)}$ for all $j = 1, \dots, m$.
5. Reordering the columns $(a_{s_{\pi(1)}}, \dots, a_{s_{\pi(m)}})$ into strictly increasing index order $(a_{s_1}, \dots, a_{s_m})$ multiplies the determinant by $\operatorname{sgn}(\pi)$ (since permuting columns by $\pi$ acts by $\operatorname{sgn}(\pi)$ under the alternating property), giving $\det(a_{k_1}, \dots, a_{k_m}) = \operatorname{sgn}(\pi) \det(A_{[m], S})$.
6. Grouping the sum in Step 2 by $S \in \binom{[n]}{m}$ gives
   $$\det(A B) = \sum_{S \in \binom{[n]}{m}} \det(A_{[m], S}) \left(\sum_{\pi \in S_m} \operatorname{sgn}(\pi) \prod_{j=1}^m B_{s_{\pi(j)}, j}\right).$$
   Reindexing the inner sum via $\sigma := \pi^{-1}$ (so $\operatorname{sgn}(\sigma) = \operatorname{sgn}(\pi)$ and $i = \pi(j) \iff j = \sigma(i)$) identifies the inner sum with $\sum_{\sigma \in S_m} \operatorname{sgn}(\sigma) \prod_{i=1}^m (B_{S, [m]})_{i, \sigma(i)} = \det(B_{S, [m]})$, completing the proof.
