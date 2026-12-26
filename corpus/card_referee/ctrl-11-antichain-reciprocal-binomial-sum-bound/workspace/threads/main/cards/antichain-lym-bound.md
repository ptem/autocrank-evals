+++
title = "Reciprocal binomial sum inequality for antichains of finite sets"
kind = "claim"
+++

## Statement

Let $n \ge 0$ be an integer, let $X$ be an $n$-element set, and let $\mathcal{F} \subseteq 2^X$ be an antichain (meaning no two distinct subsets $A, B \in \mathcal{F}$ satisfy $A \subsetneq B$).
Then $\sum_{A \in \mathcal{F}} \frac{1}{\binom{n}{|A|}} \le 1$.

## Proof

Let $\mathcal{C}$ be the set of all maximal chains $\emptyset = C_0 \subsetneq C_1 \subsetneq \dots \subsetneq C_n = X$ in $2^X$.
Each maximal chain corresponds bijectively to a linear ordering $(x_1, \dots, x_n)$ of $X$ via $C_i = \{x_1, \dots, x_i\}$ (for $n = 0$, there is $0! = 1$ maximal chain, consisting solely of $C_0 = \emptyset$), so $|\mathcal{C}| = n!$.
For any subset $A \subseteq X$ of size $k = |A|$, let $\mathcal{C}_A = \{C \in \mathcal{C} : A \in C\}$. A chain contains $A$ precisely when its ordering places the $k$ elements of $A$ first and the $n - k$ elements of $X \setminus A$ last, so $|\mathcal{C}_A| = |A|!(n - |A|)!$.
For any distinct $A, B \in \mathcal{F}$, $\mathcal{C}_A$ and $\mathcal{C}_B$ are disjoint: any chain containing both $A$ and $B$ would force $A \subsetneq B$ or $B \subsetneq A$, contradicting that $\mathcal{F}$ is an antichain.
Summing cardinalities of these pairwise disjoint subsets of $\mathcal{C}$ yields $\sum_{A \in \mathcal{F}} |A|!(n - |A|)! = \sum_{A \in \mathcal{F}} |\mathcal{C}_A| = |\bigcup_{A \in \mathcal{F}} \mathcal{C}_A| \le |\mathcal{C}| = n!$.
Dividing both sides by $n! \ge 1$ gives $\sum_{A \in \mathcal{F}} \binom{n}{|A|}^{-1} \le 1$.
