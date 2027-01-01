+++
title = "Neighborhood cardinality criterion for left-saturating bipartite matchings"
kind = "claim"
deps = ["bipartite-matching-terms"]

[[checks]]
id = "check-neighborhood-matching"
kind = "falsification"
path = "checks/check-neighborhood-matching.py"
+++

## Statement

Let $G = (A \sqcup B, E)$ be a finite simple bipartite graph (`bipartite-matching-terms`). Then $G$ admits an $A$-saturating matching if and only if $|N_G(S)| \ge |S|$ for every subset $S \subseteq A$.

## Proof

1. ($\Rightarrow$) Suppose $M \subseteq E$ is an $A$-saturating matching, and let $S \subseteq A$. For each $a \in S$, let $m(a) \in B$ be the unique vertex matched to $a$ by $M$. Then $m(a) \in N_G(S)$ for all $a \in S$, and since edges of $M$ are vertex-disjoint, $a \mapsto m(a)$ is injective on $S$. Hence $|N_G(S)| \ge |\{m(a) : a \in S\}| = |S|$.
2. ($\Leftarrow$) Conversely, assume $|N_G(S)| \ge |S|$ for every $S \subseteq A$, and proceed by strong induction on $|A| \ge 0$.
3. Base cases: if $|A| = 0$, the empty matching $M = \emptyset$ vacuously saturates $A$. If $|A| = 1$, write $A = \{a\}$; the hypothesis gives $|N_G(\{a\})| \ge 1$, so choosing any $b \in N_G(\{a\})$ yields the $A$-saturating matching $\{\{a, b\}\}$.
4. Inductive step: assume $|A| \ge 2$ and the sufficiency holds for every finite bipartite graph whose left part has strictly fewer than $|A|$ vertices. Split into two exhaustive cases.
5. Case 1: every nonempty proper subset $S \subsetneq A$ satisfies $|N_G(S)| \ge |S| + 1$. Pick any $a_0 \in A$; since $|N_G(\{a_0\})| \ge 1$, pick $b_0 \in N_G(\{a_0\})$, and form the induced bipartite subgraph $G' := G - \{a_0, b_0\}$ with left part $A' := A \setminus \{a_0\}$ (size $|A| - 1$) and right part $B' := B \setminus \{b_0\}$. For every nonempty $S \subseteq A'$, $S$ is a nonempty proper subset of $A$, so removing the single vertex $b_0$ yields $|N_{G'}(S)| \ge |N_G(S)| - 1 \ge (|S| + 1) - 1 = |S|$ (while $|N_{G'}(\emptyset)| = 0 \ge 0$). By induction, $G'$ admits an $A'$-saturating matching $M'$, and $M := M' \cup \{\{a_0, b_0\}\}$ is an $A$-saturating matching of $G$.
6. Case 2: there exists a nonempty proper subset $S_0 \subsetneq A$ satisfying $|N_G(S_0)| = |S_0|$. Let $G_1$ be the induced bipartite subgraph on $S_0 \sqcup N_G(S_0)$, and let $G_2$ be the induced bipartite subgraph on $(A \setminus S_0) \sqcup (B \setminus N_G(S_0))$. Both left parts have sizes $1 \le |S_0| < |A|$ and $1 \le |A \setminus S_0| < |A|$.
   - For any $S \subseteq S_0$, all $G$-neighbors of $S$ lie in $N_G(S_0)$, so $N_{G_1}(S) = N_G(S)$ and hence $|N_{G_1}(S)| = |N_G(S)| \ge |S|$.
   - For any $T \subseteq A \setminus S_0$, the $G$-neighborhood of $S_0 \cup T$ decomposes as the disjoint union $N_G(S_0 \cup T) = N_G(S_0) \sqcup N_{G_2}(T)$. Because $S_0$ and $T$ are disjoint, $|N_G(S_0)| + |N_{G_2}(T)| = |N_G(S_0 \cup T)| \ge |S_0 \cup T| = |S_0| + |T|$; canceling $|N_G(S_0)| = |S_0|$ yields $|N_{G_2}(T)| \ge |T|$.
   By the strong induction hypothesis, $G_1$ admits an $S_0$-saturating matching $M_1$ and $G_2$ admits an $(A \setminus S_0)$-saturating matching $M_2$. Because $G_1$ and $G_2$ are vertex-disjoint, $M_1 \cup M_2$ is an $A$-saturating matching of $G$.
