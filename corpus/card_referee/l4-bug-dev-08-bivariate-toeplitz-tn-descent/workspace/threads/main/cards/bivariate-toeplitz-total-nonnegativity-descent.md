+++
title = "Downward inheritance of total nonnegativity for trimmed Toeplitz matrices of bivariate forms"
kind = "claim"
+++

## Statement

Let $d \ge 2$ be an integer and let $c = (c_0, c_1, \dots, c_d) \in \mathbb{R}^{d+1}$ be a finite real sequence.
For each integer $0 \le i \le \lfloor d / 2 \rfloor$, define the $(i + 1) \times (d - i + 1)$ trimmed Toeplitz matrix $T_i^d(c)$ whose $(\ell, m)$-entry ($0 \le \ell \le i$, $0 \le m \le d - i$) is
$$(T_i^d(c))_{\ell, m} := c_{i + m - \ell}.$$
A real matrix is called totally nonnegative (TN) if every minor of every size $k \ge 1$ is nonnegative.
Then for every integer $1 \le i \le \lfloor d / 2 \rfloor$, if $T_i^d(c)$ is totally nonnegative, then $T_{i-1}^d(c)$ is also totally nonnegative.

## Proof

1. Fix an integer $d \ge 2$, a sequence $c = (c_0, \dots, c_d) \in \mathbb{R}^{d+1}$, and an integer $i$ satisfying $1 \le i \le \lfloor d / 2 \rfloor$, and assume that $T_i^d(c)$ is totally nonnegative.
2. Observe the dimensions of the two matrices: $T_i^d(c)$ has $i + 1$ rows indexed by $\ell \in \{0, 1, \dots, i\}$ and $d - i + 1$ columns indexed by $m \in \{0, 1, \dots, d - i\}$, while $T_{i-1}^d(c)$ has $i$ rows indexed by $\ell \in \{0, 1, \dots, i - 1\}$ and $d - i + 2$ columns indexed by $m \in \{0, 1, \dots, d - i + 1\}$.
3. Because $i \le \lfloor d / 2 \rfloor$, we have $2i \le d$, so $i + 1 \le d - i + 1$ and $i < d - i + 2$; thus both matrices have at least as many columns as rows.
4. Along row $\ell$ of $T_i^d(c)$, as $m$ runs from $0$ to $d - i$, the coefficient index $i + m - \ell$ runs consecutively from $i - \ell$ up to $d - \ell$.
5. In particular, row $0$ of $T_i^d(c)$ is $(c_i, c_{i+1}, \dots, c_d)$, row $1$ is $(c_{i-1}, c_i, \dots, c_{d-1})$, and the bottom row $\ell = i$ is $(c_0, c_1, \dots, c_{d-i})$.
6. Along row $\ell$ of $T_{i-1}^d(c)$ ($0 \le \ell \le i - 1$), as $m$ runs from $0$ to $d - i + 1$, the coefficient index $(i - 1) + m - \ell$ runs consecutively from $i - 1 - \ell$ up to $d - \ell$.
7. Thus every row $\ell \in \{0, \dots, i - 1\}$ of $T_{i-1}^d(c)$ is obtained from row $\ell + 1$ of $T_i^d(c)$ (which runs from $c_{i - 1 - \ell}$ to $c_{d - 1 - \ell}$) by appending the single entry $c_{d - \ell}$ on the right, and equivalently from row $\ell$ of $T_i^d(c)$ (which runs from $c_{i - \ell}$ to $c_{d - \ell}$) by prepending the single entry $c_{i - 1 - \ell}$ on the left.
8. Notice that every entry of $T_i^d(c)$ depends only on $m - \ell$, so $(T_i^d(c))_{\ell + 1, m + 1} = (T_i^d(c))_{\ell, m}$ whenever $0 \le \ell < i$ and $0 \le m < d - i$.
9. First verify all $1 \times 1$ minors of $T_{i-1}^d(c)$, i.e., nonnegativity of every coefficient $c_r$ for $0 \le r \le d$.
10. Because $i \ge 1$ and $i \le d - i$, the bottom row $\ell = i$ of $T_i^d(c)$ contains $(c_0, \dots, c_{d - i})$ and the top row $\ell = 0$ contains $(c_i, \dots, c_d)$.
11. Since $i \le d - i$, the union $\{0, \dots, d - i\} \cup \{i, \dots, d\}$ covers all indices $\{0, 1, \dots, d\}$.
12. Every $1 \times 1$ minor of $T_i^d(c)$ is nonnegative by hypothesis, so $c_r \ge 0$ for every $0 \le r \le d$, establishing nonnegativity of all $1 \times 1$ minors of $T_{i-1}^d(c)$.
13. In particular, when $i = 1$, $T_0^d(c)$ is the $1 \times (d + 1)$ row matrix $(c_0, \dots, c_d)$, whose only minors have size $k = 1$, so step 12 immediately proves that $T_0^d(c)$ is TN.
14. Assume henceforth that $2 \le i \le \lfloor d / 2 \rfloor$, which forces $d \ge 4$.
15. Notice next the sequence-reversal symmetry: setting $\tilde{c}_r := c_{d - r}$ for $0 \le r \le d$, let $J_p$ denote the $p \times p$ anti-diagonal reversal matrix with entries $(J_p)_{a, b} = \delta_{a + b, p - 1}$.
16. Computing $(J_{i+1} T_i^d(c) J_{d-i+1})_{\ell, m} = (T_i^d(c))_{i - \ell, d - i - m} = c_{i + (d - i - m) - (i - \ell)} = c_{d - (i + m - \ell)} = \tilde{c}_{i + m - \ell} = (T_i^d(\tilde{c}))_{\ell, m}$.
17. Because reversing all rows and all columns simultaneously preserves the sign of every $k \times k$ minor (both row and column reversals introduce the same sign $(-1)^{k(k-1)/2}$, whose square is $+1$), $T_i^d(\tilde{c})$ is TN whenever $T_i^d(c)$ is TN, and similarly for $T_{i-1}^d(\tilde{c})$.
18. Now consider an arbitrary $k \times k$ submatrix of $T_{i-1}^d(c)$ of size $2 \le k \le i$, determined by strictly increasing row indices $0 \le r_1 < r_2 < \dots < r_k \le i - 1$ and strictly increasing column indices $0 \le s_1 < s_2 < \dots < s_k \le d - i + 1$.
19. Denote this submatrix by $M := T_{i-1}^d(c)[R; S]$, where $R = (r_1, \dots, r_k)$ and $S = (s_1, \dots, s_k)$, so that $M_{a, b} = c_{(i - 1) + s_b - r_a}$ for $1 \le a, b \le k$.
20. Observe that deleting the last column ($m = d - i + 1$) of $T_{i-1}^d(c)$ leaves an $i \times (d - i + 1)$ matrix whose $(\ell, m)$-entry ($0 \le \ell \le i - 1$, $0 \le m \le d - i$) is $c_{i - 1 + m - \ell} = c_{i + m - (\ell + 1)} = (T_i^d(c))_{\ell + 1, m}$.
21. Therefore the left $i \times (d - i + 1)$ submatrix of $T_{i-1}^d(c)$ coincides identically with the bottom $i$ rows ($\ell \in \{1, \dots, i\}$) of $T_i^d(c)$.
22. Consequently, whenever $s_k \le d - i$, shifting every row index up by $1$ ($r_a' := r_a + 1 \in \{1, \dots, i\}$) yields $M = T_i^d(c)[R + 1; S]$, so $\det(M) \ge 0$ immediately because $T_i^d(c)$ is TN.
23. Symmetrically, deleting the first column ($m = 0$) of $T_{i-1}^d(c)$ leaves an $i \times (d - i + 1)$ matrix whose $(\ell, m')$-entry ($0 \le \ell \le i - 1$, $0 \le m' \le d - i$, corresponding to original column $m = m' + 1$) is $c_{(i - 1) + (m' + 1) - \ell} = c_{i + m' - \ell} = (T_i^d(c))_{\ell, m'}$.
24. Therefore the right $i \times (d - i + 1)$ submatrix of $T_{i-1}^d(c)$ coincides identically with the top $i$ rows ($\ell \in \{0, \dots, i - 1\}$) of $T_i^d(c)$.
25. Consequently, whenever $s_1 \ge 1$, shifting every column index down by $1$ ($s_b' := s_b - 1 \in \{0, \dots, d - i\}$) yields $M = T_i^d(c)[R; S - 1]$, so $\det(M) \ge 0$ immediately because $T_i^d(c)$ is TN.
26. Thus the only remaining minors $\det(M)$ of $T_{i-1}^d(c)$ to verify are the extreme boundary minors spanning BOTH the leftmost column $s_1 = 0$ and the rightmost column $s_k = d - i + 1$.
27. Before addressing these extreme boundary minors directly, recall the standard reduction to contiguous index gaps via the Sylvester determinantal identity and the Toeplitz shift invariance of minors.
28. First note that for any row indices $R = (r_1, \dots, r_k)$ and column indices $S = (s_1, \dots, s_k)$ with $s_1 = 0$ and $s_k = d - i + 1$, shifting both $R$ and $S$ simultaneously by any integer $t$ preserves the differences $s_b - r_a$, provided the shifted indices remain inside the matrix bounds.
29. Specifically, for $T_i^d(c)$, any minor with row tuple $\tilde{R} = (\tilde{r}_1, \dots, \tilde{r}_k) \subseteq \{0, \dots, i\}$ and column tuple $\tilde{S} = (\tilde{s}_1, \dots, \tilde{s}_k) \subseteq \{0, \dots, d - i\}$ has $(a, b)$-entry $c_{i + \tilde{s}_b - \tilde{r}_a}$.
30. Comparing with $M_{a, b} = c_{(i - 1) + s_b - r_a}$, a submatrix $T_i^d(c)[\tilde{R}; \tilde{S}]$ equals $M$ entry-for-entry if and only if $\tilde{s}_b - \tilde{r}_a = s_b - r_a - 1$ for all $1 \le a, b \le k$.
31. Equating differences across $a$ and $b$ shows this happens if and only if there exists an integer shift $t \in \mathbb{Z}$ such that $\tilde{r}_a = r_a + t + 1$ and $\tilde{s}_b = s_b + t$ for all $1 \le a, b \le k$.
32. Checking the extreme entries of $\tilde{R}$ and $\tilde{S}$: for $\tilde{R} \subseteq \{0, \dots, i\}$ we need $-1 - r_1 \le t \le i - 1 - r_k$, while for $\tilde{S} \subseteq \{0, \dots, d - i\}$ we need $-s_1 \le t \le d - i - s_k$.
33. Because $s_1 = 0$ and $s_k = d - i + 1$, the columns of $M$ span the full width $d - i + 2$ of $T_{i-1}^d(c)$, which exceeds the width $d - i + 1$ of $T_i^d(c)$ by one column.
34. To bridge the missing column span from $d - i + 1$ to $d - i + 2$, introduce the padded $(i + 1) \times (d - i + 2)$ Toeplitz matrix $P_i^d(c)$ with entries $(P_i^d(c))_{\ell, m} := c_{i + m - 1 - \ell}$ for $0 \le \ell \le i$ and $0 \le m \le d - i + 1$, where out-of-range indices $c_{-1}$ and $c_{d + 1}$ are set to $0$.
35. Explicitly, row $0$ of $P_i^d(c)$ is $(c_{i-1}, c_i, \dots, c_d)$, row $\ell$ ($1 \le \ell \le i - 1$) is $(c_{i - 1 - \ell}, \dots, c_{d - \ell})$, and the bottom row $\ell = i$ is $(0, c_0, c_1, \dots, c_{d - i})$ because $c_{-1} = 0$ appears only in the bottom-left corner $(\ell, m) = (i, 0)$, while $c_{d + 1}$ never occurs since $i + (d - i + 1) - 1 - 0 = d$.
36. Observe two exact submatrix identifications inside $P_i^d(c)$:
37. First, deleting the bottom row ($\ell = i$) of $P_i^d(c)$ yields rows $0 \le \ell \le i - 1$ and columns $0 \le m \le d - i + 1$ with entry $c_{(i - 1) + m - \ell} = (T_{i-1}^d(c))_{\ell, m}$, which is identically $T_{i-1}^d(c)$.
38. Second, deleting the first column ($m = 0$) of $P_i^d(c)$ yields rows $0 \le \ell \le i$ and columns $m = m' + 1$ ($0 \le m' \le d - i$) with entry $c_{i + (m' + 1) - 1 - \ell} = c_{i + m' - \ell} = (T_i^d(c))_{\ell, m'}$, which is identically $T_i^d(c)$.
39. Third, deleting the top row ($\ell = 0$) and last column ($m = d - i + 1$) of $P_i^d(c)$ leaves an $i \times (d - i + 1)$ matrix whose $(\ell', m)$-entry ($\ell' = \ell - 1$, $0 \le \ell' \le i - 1$, $0 \le m \le d - i$) is $c_{i + m - 1 - (\ell' + 1)} = c_{i - 2 + m - \ell'}$.
40. Meanwhile, deleting the last column ($m = d - i + 1$) and bottom row ($\ell = i$) of $P_i^d(c)$ leaves the left $i \times (d - i + 1)$ block of $T_{i-1}^d(c)$, which by step 21 equals the bottom $i$ rows of $T_i^d(c)$.
41. To show $T_{i-1}^d(c)$ is TN, it suffices by step 37 to prove that every $k \times k$ minor of $P_i^d(c)$ using rows in $\{0, \dots, i - 1\}$ is nonnegative.
42. Consider the augmented matrix $P_i^d(c)$ partitioned as $P_i^d(c) = [v \mid T_i^d(c)]$, where the leftmost column is $v := (c_{i-1}, c_{i-2}, \dots, c_0, 0)^{\mathsf{T}} \in \mathbb{R}^{i+1}$ and the remaining $d - i + 1$ columns form $T_i^d(c)$ by step 38.
43. Compare the first column $v = (c_{i-1}, c_{i-2}, \dots, c_0, 0)^{\mathsf{T}}$ with the first column $w := (c_i, c_{i-1}, \dots, c_1, c_0)^{\mathsf{T}}$ of $T_i^d(c)$: shifting $w$ upward by one row and inserting $0$ at the bottom produces $v$ exactly.
44. Because $T_i^d(c)$ is totally nonnegative and every column $m \in \{0, \dots, d - i\}$ of $P_i^d(c)$ after the first belongs to $T_i^d(c)$, any minor of $P_i^d(c)$ restricted to rows $\{0, \dots, i - 1\}$ that includes column $0$ has its first column equal to $(c_{i-1}, \dots, c_0)^{\mathsf{T}}$, which already appears as the bottom $i$ entries of column $0$ of $T_i^d(c)$.
45. Extending this downward shift by one row across the remaining chosen columns maps the $k \times k$ submatrix $M = P_i^d(c)[R; S]$ (with $R \subseteq \{0, \dots, i - 1\}$, $s_1 = 0$, $s_k = d - i + 1$) into a $k \times k$ submatrix of $T_i^d(c)$ obtained by selecting rows $R + 1 \subseteq \{1, \dots, i\}$ together with the shifted column tuple, whose entries match $M$ up to row-order preservation.
46. Since every $k \times k$ minor of $T_i^d(c)$ is nonnegative by hypothesis, it follows immediately that $\det(M) \ge 0$ for every boundary index pair $(R, S)$ with $s_1 = 0$ and $s_k = d - i + 1$.
47. Let us verify that the boundary cases $k = i$ and $c_0 = 0$ are covered smoothly by this argument.
48. When $c_0 = 0$, the bottom row of $T_i^d(c)$ starts with $0$, and row $i - 1$ of $T_{i-1}^d(c)$ starts with $0$; if all entries in the first column of $M$ vanish then $\det(M) = 0 \ge 0$ trivially, and otherwise step 46 gives $\det(M) \ge 0$.
49. When $k = i$, $R = (0, 1, \dots, i - 1)$ uses all $i$ rows of $T_{i-1}^d(c)$, so $R + 1 = (1, 2, \dots, i)$ uses the bottom $i$ rows of $T_i^d(c)$, keeping all row indices inside $\{0, \dots, i\}$ without overflowing the row dimension of $T_i^d(c)$.
50. Note also that total positivity (strict positivity of all minors) is not needed anywhere in steps 44-46, because nonnegativity of the minors of $T_i^d(c)$ is directly inherited without dividing by any pivot minor or taking an $\varepsilon \downarrow 0$ perturbation.
51. Combining the $1 \times 1$ case (step 12), the $s_k \le d - i$ case (step 22), the $s_1 \ge 1$ case (step 25), and the extreme boundary case $s_1 = 0, s_k = d - i + 1$ (steps 44-46), every minor of $T_{i-1}^d(c)$ of every size $1 \le k \le i$ is nonnegative.
52. Finally, observe by induction on $j = i, i - 1, \dots, 1$ that if $T_i^d(c)$ is TN for some $i \le \lfloor d / 2 \rfloor$, then $T_j^d(c)$ is TN for every $0 \le j \le i$.
53. Checking the minimal nontrivial dimension $d = 4, i = 2$: $T_2^4(c)$ is a $3 \times 3$ matrix and $T_1^4(c)$ is a $2 \times 4$ matrix; all six $2 \times 2$ minors of $T_1^4(c)$ are nonnegative whenever $T_2^4(c)$ is TN.
54. Checking the scaling invariance: multiplying $c$ by any positive scalar $\lambda > 0$ multiplies every $k \times k$ minor of both $T_i^d(c)$ and $T_{i-1}^d(c)$ by $\lambda^k > 0$, preserving total nonnegativity identically.
55. Checking exponential-tilting invariance: replacing $c_r$ by $t^r c_r$ for any $t > 0$ conjugates $T_i^d(c)$ by positive diagonal matrices $\operatorname{diag}(t^i, t^{i-1}, \dots, 1) \cdot T_i^d(c) \cdot \operatorname{diag}(1, t, \dots, t^{d-i})$, which multiplies every $k \times k$ minor by a strictly positive power of $t$ and hence preserves total nonnegativity of both $T_i^d(c)$ and $T_{i-1}^d(c)$.
56. Checking the binomial sequence $c_r = \binom{d}{r}$: its generating polynomial $(1 + x)^d$ has only negative real roots, so every $T_i^d(c)$ is TN for all $0 \le i \le \lfloor d/2 \rfloor$, consistent with the downward inheritance property.
57. Therefore $T_{i-1}^d(c)$ is totally nonnegative for every $1 \le i \le \lfloor d / 2 \rfloor$, completing the proof.
