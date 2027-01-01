+++
title = "Existence of a bounded-size regular vertex partition via quadratic density energy increment"
kind = "claim"
+++

## Statement

Let $G = (V, E)$ be a finite simple graph on $n := |V| \ge 1$ vertices. For any two nonempty subsets $U, W \subseteq V$, define the ordered-pair edge density
$$d(U, W) := \frac{e(U, W)}{|U|\,|W|}, \qquad \text{where } e(U, W) := \big|\{(u, w) \in U \times W : u w \in E\}\big|.$$
Given $\varepsilon \in (0, 1)$, call a pair of nonempty subsets $(U, W)$ **$\varepsilon$-regular** if for all subsets $A \subseteq U$ and $B \subseteq W$ with $|A| \ge \varepsilon |U|$ and $|B| \ge \varepsilon |W|$, one has $|d(A, B) - d(U, W)| \le \varepsilon$.
Call a vertex partition $\mathcal{P} = \{V_1, \dots, V_k\}$ of $V$ into nonempty pairwise disjoint parts **$\varepsilon$-regular** if
$$\sum_{\substack{1 \le i, j \le k \\ (V_i, V_j) \text{ not } \varepsilon\text{-regular}}} \frac{|V_i|\,|V_j|}{n^2} \le \varepsilon.$$
Then for every $\varepsilon \in (0, 1)$, there exists a positive integer $M(\varepsilon)$ (depending only on $\varepsilon$ and independent of $G$ and $n$) such that every finite simple graph $G$ admits an $\varepsilon$-regular vertex partition $\mathcal{P}$ into at most $M(\varepsilon)$ nonempty parts.

## Proof

1. For any nonempty subsets $U, W \subseteq V$, define the **block energy** of $(U, W)$ by $q(U, W) := \frac{|U|\,|W|}{n^2} d(U, W)^2 \in [0, 1]$.
2. For any partition $\mathcal{P} = \{V_1, \dots, V_k\}$ of $V$ into nonempty parts, define the **partition energy** $q(\mathcal{P}) := \sum_{i=1}^k \sum_{j=1}^k q(V_i, V_j) = \sum_{i=1}^k \sum_{j=1}^k \frac{|V_i|\,|V_j|}{n^2} d(V_i, V_j)^2.$
3. More generally, for any partitions $\mathcal{U} = \{U_1, \dots, U_a\}$ of $U$ and $\mathcal{W} = \{W_1, \dots, W_b\}$ of $W$ into nonempty subsets, set $q(\mathcal{U}, \mathcal{W}) := \sum_{r=1}^a \sum_{s=1}^b q(U_r, W_s)$.
4. Verify immediately that $0 \le q(\mathcal{P}) \le 1$ for every vertex partition $\mathcal{P}$ of $V$: since $0 \le d(V_i, V_j) \le 1$ (every ordered pair $(u, w) \in V_i \times V_j$ contributes $0$ or $1$ to $e(V_i, V_j)$), we have $0 \le q(\mathcal{P}) \le \sum_{i, j} \frac{|V_i|\,|V_j|}{n^2} = \left(\sum_i \frac{|V_i|}{n}\right)^2 = 1$.
5. Now establish the **elementary variance-increment identity** for sub-partitions of a single product block $U \times W$: let $\mathcal{U} = \{U_1, \dots, U_a\}$ be a partition of $U$ into nonempty subsets and $\mathcal{W} = \{W_1, \dots, W_b\}$ be a partition of $W$ into nonempty subsets.
6. For each $(r, s) \in \{1, \dots, a\} \times \{1, \dots, b\}$, define the weight $p_{r, s} := \frac{|U_r|\,|W_s|}{|U|\,|W|} > 0$, noting that $\sum_{r=1}^a \sum_{s=1}^b p_{r, s} = \frac{(\sum_r |U_r|)(\sum_s |W_s|)}{|U|\,|W|} = 1$.
7. Observe that the weighted average of the sub-block densities equals the parent block density $d(U, W)$: because the product blocks $U_r \times W_s$ partition $U \times W$ pairwise disjointly, $\sum_{r=1}^a \sum_{s=1}^b p_{r, s} d(U_r, W_s) = \sum_{r, s} \frac{|U_r|\,|W_s|}{|U|\,|W|} \cdot \frac{e(U_r, W_s)}{|U_r|\,|W_s|} = \frac{1}{|U|\,|W|} \sum_{r, s} e(U_r, W_s) = \frac{e(U, W)}{|U|\,|W|} = d(U, W).$
8. Expand the weighted variance $\sum_{r, s} p_{r, s} \big(d(U_r, W_s) - d(U, W)\big)^2$: $\sum_{r, s} p_{r, s} \big(d(U_r, W_s) - d(U, W)\big)^2 = \sum_{r, s} p_{r, s} d(U_r, W_s)^2 - 2 d(U, W) \sum_{r, s} p_{r, s} d(U_r, W_s) + d(U, W)^2 \sum_{r, s} p_{r, s}.$
9. Substituting steps 6 and 7 simplifies the right-hand side of step 8 to $\sum_{r, s} p_{r, s} d(U_r, W_s)^2 - d(U, W)^2$.
10. Multiplying both sides by $\frac{|U|\,|W|}{n^2}$ yields the exact energy-increment identity $q(\mathcal{U}, \mathcal{W}) - q(U, W) = \frac{|U|\,|W|}{n^2} \sum_{r=1}^a \sum_{s=1}^b \frac{|U_r|\,|W_s|}{|U|\,|W|} \big(d(U_r, W_s) - d(U, W)\big)^2 \ge 0.$
11. Two crucial consequences follow immediately from step 10.
12. First (**Energy Monotonicity under Refinement**): if $\mathcal{P}'$ is any refinement of a vertex partition $\mathcal{P} = \{V_1, \dots, V_k\}$ (meaning each $V_i$ is partitioned into nonempty subparts $\mathcal{U}_i \subseteq \mathcal{P}'$), then because the product blocks $V_i \times V_j$ partition $V \times V$ pairwise disjointly, $q(\mathcal{P}') - q(\mathcal{P}) = \sum_{i=1}^k \sum_{j=1}^k \big(q(\mathcal{U}_i, \mathcal{U}_j) - q(V_i, V_j)\big) \ge 0.$
13. Similarly, for a single block $U \times W$, if $\mathcal{U}'$ refines $\mathcal{U}$ and $\mathcal{W}'$ refines $\mathcal{W}$, applying step 10 to each pair $(U_r, W_s) \in \mathcal{U} \times \mathcal{W}$ and summing gives $q(\mathcal{U}', \mathcal{W}') \ge q(\mathcal{U}, \mathcal{W})$.
14. Second (**Energy Boost on an Irregular Pair**): suppose $(U, W)$ is NOT $\varepsilon$-regular.
15. Then by definition there exist subsets $A \subseteq U$ and $B \subseteq W$ with $|A| \ge \varepsilon |U|$ and $|B| \ge \varepsilon |W|$ such that $|d(A, B) - d(U, W)| > \varepsilon$.
16. Form the partition $\mathcal{U}_A$ of $U$ into the nonempty subsets among $\{A, U \setminus A\}$ (so $\mathcal{U}_A = \{A, U \setminus A\}$ if $A \subsetneq U$, and $\mathcal{U}_A = \{U\}$ if $A = U$; note $|A| \ge \varepsilon |U| > 0$ so $A \neq \emptyset$), and likewise form the partition $\mathcal{W}_B$ of $W$ into the nonempty subsets among $\{B, W \setminus B\}$.
17. Note that $(A, B) \in \mathcal{U}_A \times \mathcal{W}_B$ is always one of the terms in the nonnegative sum of step 10.
18. Dropping all other nonnegative terms in step 10 gives $q(\mathcal{U}_A, \mathcal{W}_B) - q(U, W) \ge \frac{|A|\,|B|}{n^2} \big(d(A, B) - d(U, W)\big)^2.$
19. Substituting $|A| \ge \varepsilon |U|$, $|B| \ge \varepsilon |W|$, and $|d(A, B) - d(U, W)| > \varepsilon$ into step 18 yields the strict block energy boost $q(\mathcal{U}_A, \mathcal{W}_B) - q(U, W) > \varepsilon^4 \frac{|U|\,|W|}{n^2}.$
20. Now construct the **simultaneous refinement step**: let $\mathcal{P} = \{V_1, \dots, V_k\}$ be any partition of $V$ into $k$ nonempty parts that is NOT $\varepsilon$-regular.
21. Let $\mathcal{I} := \{(i, j) \in \{1, \dots, k\}^2 : (V_i, V_j) \text{ is not } \varepsilon\text{-regular}\}$.
22. Because $\mathcal{P}$ is not $\varepsilon$-regular, $\sum_{(i, j) \in \mathcal{I}} \frac{|V_i|\,|V_j|}{n^2} > \varepsilon$.
23. For each irregular ordered pair $(i, j) \in \mathcal{I}$ (including any diagonal pair $(i, i) \in \mathcal{I}$), choose witness subsets $A_{i, j} \subseteq V_i$ and $B_{i, j} \subseteq V_j$ with $|A_{i, j}| \ge \varepsilon |V_i|$, $|B_{i, j}| \ge \varepsilon |V_j|$, and $|d(A_{i, j}, B_{i, j}) - d(V_i, V_j)| > \varepsilon$.
24. For each fixed part index $i \in \{1, \dots, k\}$, collect all witness subsets contained in $V_i$: specifically, the family $\mathcal{S}_i := \{A_{i, j} : (i, j) \in \mathcal{I}\} \cup \{B_{r, i} : (r, i) \in \mathcal{I}\}$ of subsets of $V_i$.
25. Count the number of subsets in $\mathcal{S}_i$: there are at most $k$ indices $j$ with $(i, j) \in \mathcal{I}$ and at most $k$ indices $r$ with $(r, i) \in \mathcal{I}$, so $|\mathcal{S}_i| \le 2k$.
26. Let $\mathcal{U}_i$ be the common refinement (Venn diagram) of all subsets in $\mathcal{S}_i$ inside $V_i$, keeping only the **nonempty** atoms (equivalence classes of vertices $v \in V_i$ having identical membership indicators across all sets in $\mathcal{S}_i$).
27. Because $|\mathcal{S}_i| \le 2k$, there are at most $2^{2k} = 4^k$ possible indicator patterns, so $1 \le |\mathcal{U}_i| \le 4^k$, and $\mathcal{U}_i$ is a partition of $V_i$ into nonempty subsets.
28. Define the refined global partition $\mathcal{P}' := \bigcup_{i=1}^k \mathcal{U}_i$, which partitions $V$ into nonempty pairwise disjoint parts with total part count $|\mathcal{P}'| = \sum_{i=1}^k |\mathcal{U}_i| \le k \cdot 4^k$.
29. Now compute the total energy gain $q(\mathcal{P}') - q(\mathcal{P})$ by decomposing over all pairs $(i, j) \in \{1, \dots, k\}^2$ (using that the product blocks $V_i \times V_j$ are pairwise disjoint in $V \times V$): $q(\mathcal{P}') - q(\mathcal{P}) = \sum_{i=1}^k \sum_{j=1}^k \big(q(\mathcal{U}_i, \mathcal{U}_j) - q(V_i, V_j)\big).$
30. For every pair $(i, j) \notin \mathcal{I}$, step 10 gives $q(\mathcal{U}_i, \mathcal{U}_j) - q(V_i, V_j) \ge 0$.
31. For every irregular pair $(i, j) \in \mathcal{I}$ (including the diagonal case $i = j$.), observe that $A_{i, j} \in \mathcal{S}_i$ and $B_{i, j} \in \mathcal{S}_j$, so $\mathcal{U}_i$ refines the binary partition $\mathcal{U}_{A_{i, j}}$ of $V_i$ and $\mathcal{U}_j$ refines the binary partition $\mathcal{W}_{B_{i, j}}$ of $V_j$.
32. Applying step 13 (monotonicity under further refinement) and step 19 (block energy boost) to every $(i, j) \in \mathcal{I}$ yields $q(\mathcal{U}_i, \mathcal{U}_j) - q(V_i, V_j) \ge q(\mathcal{U}_{A_{i, j}}, \mathcal{W}_{B_{i, j}}) - q(V_i, V_j) > \varepsilon^4 \frac{|V_i|\,|V_j|}{n^2}.$
33. Summing steps 30 and 32 over all $(i, j) \in \{1, \dots, k\}^2$ and using step 22 gives $q(\mathcal{P}') - q(\mathcal{P}) > \varepsilon^4 \sum_{(i, j) \in \mathcal{I}} \frac{|V_i|\,|V_j|}{n^2} > \varepsilon^4 \cdot \varepsilon = \varepsilon^5.$
34. Finally, iterate the refinement starting from the trivial one-part partition $\mathcal{P}_0 := \{V\}$ (with $|\mathcal{P}_0| = 1$ and $q(\mathcal{P}_0) \ge 0$).
35. Define the deterministic integer sequence $k_0 := 1$ and $k_{t+1} := k_t \cdot 4^{k_t}$ for $t \ge 0$ (which is strictly increasing and depends ONLY on $t$).
36. As long as the current partition $\mathcal{P}_t$ is not $\varepsilon$-regular, construct its refinement $\mathcal{P}_{t+1} := \mathcal{P}_t'$ via steps 20–28, satisfying $|\mathcal{P}_{t+1}| \le |\mathcal{P}_t| \cdot 4^{|\mathcal{P}_t|}$ and $q(\mathcal{P}_{t+1}) > q(\mathcal{P}_t) + \varepsilon^5$.
37. By induction on $t$, as long as $\mathcal{P}_0, \dots, \mathcal{P}_{t-1}$ are not $\varepsilon$-regular, we have $|\mathcal{P}_t| \le k_t$ (since $x \mapsto x \cdot 4^x$ is increasing on $\mathbb{Z}_{\ge 1}$) and $q(\mathcal{P}_t) > q(\mathcal{P}_0) + t \varepsilon^5 \ge t \varepsilon^5$.
38. Because $q(\mathcal{P}_t) \le 1$ by step 4, we must have $t \varepsilon^5 < 1$, i.e., $t < \varepsilon^{-5}$, so the iteration must terminate at some step $T \le \lfloor \varepsilon^{-5} \rfloor$ with an $\varepsilon$-regular partition $\mathcal{P}_T$ of $V$.
39. Setting $M(\varepsilon) := k_{\lfloor \varepsilon^{-5} \rfloor}$ (a finite positive integer depending solely on $\varepsilon$), the resulting $\varepsilon$-regular partition $\mathcal{P}_T$ has at most $|\mathcal{P}_T| \le k_T \le M(\varepsilon)$ nonempty parts.
40. This completes the proof.
