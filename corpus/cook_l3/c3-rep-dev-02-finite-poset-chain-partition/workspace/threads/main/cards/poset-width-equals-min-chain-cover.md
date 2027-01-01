+++
title = "Minimum chain partition size of a finite partially ordered set"
kind = "claim"
+++

## Statement

Let $(P, \le)$ be a nonempty finite partially ordered set whose maximum antichain size (width) is $w \ge 1$. Then $P$ can be partitioned into $w$ pairwise disjoint chains.

## Proof

1. Recall first that no partition of $P$ can use fewer than $w$ chains, because any two elements of a $w$-element antichain are incomparable and hence must belong to distinct chains.
2. We proceed by induction on the width $w \ge 1$ to show that $P$ can be partitioned into $w$ pairwise disjoint chains.
3. For the base case $w = 1$, no two distinct elements of $P$ are incomparable, so $P$ is itself a single chain and $\{P\}$ is a partition of $P$ into $1$ chain.
4. Now let $w \ge 2$ and assume every nonempty finite partially ordered set of width at most $w - 1$ can be partitioned into at most $w - 1$ chains.
5. Select a nonempty chain $C \subseteq P$ that intersects every $w$-element antichain of $P$ (the construction and existence of such a chain $C$ remains to be established).
6. If $P \setminus C = \emptyset$, then $P = C$ is a single chain, contradicting $w \ge 2$.
7. Otherwise the subposet $P' := P \setminus C$ contains no $w$-element antichain, so $\operatorname{width}(P') \le w - 1$.
8. By the induction hypothesis, $P'$ can be partitioned into $w' \le w - 1$ pairwise disjoint chains $C_1, \dots, C_{w'}$.
9. Adjoining $C$ gives a partition of $P$ into $w' + 1 \le w$ pairwise disjoint chains; combining step 1 yields $w' + 1 = w$, completing the induction.
