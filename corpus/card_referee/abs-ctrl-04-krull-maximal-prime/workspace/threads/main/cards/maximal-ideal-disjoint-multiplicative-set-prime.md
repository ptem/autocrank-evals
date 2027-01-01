+++
title = "Existence of a prime ideal separating an ideal from a multiplicative subset"
kind = "claim"
sources = ["ref-ca#ideal-posets"]
+++

## Statement

Let $R$ be a commutative ring with $1$, let $S \subseteq R$ be a multiplicatively closed subset with $1 \in S$, and let $I \subseteq R$ be an ideal satisfying $I \cap S = \emptyset$. Then there exists a prime ideal $\mathfrak{p}$ of $R$ such that $I \subseteq \mathfrak{p}$ and $\mathfrak{p} \cap S = \emptyset$.

## Proof

1. Define $\mathcal{F} := \{J \subseteq R : J \text{ is an ideal of } R,\; I \subseteq J,\; J \cap S = \emptyset\}$, partially ordered by inclusion. Since $I \in \mathcal{F}$, the poset $\mathcal{F}$ is nonempty.
2. Let $\mathcal{C} \subseteq \mathcal{F}$ be any nonempty chain, and put $U := \bigcup_{J \in \mathcal{C}} J$. We verify $U \in \mathcal{F}$: clearly $I \subseteq U$ (as $\mathcal{C} \ne \emptyset$) and $U \cap S = \bigcup_{J \in \mathcal{C}} (J \cap S) = \emptyset$. To check that $U$ is an ideal, note $0 \in I \subseteq U$; for any $a, b \in U$, there exist $J_1, J_2 \in \mathcal{C}$ with $a \in J_1$ and $b \in J_2$; because $\mathcal{C}$ is totally ordered, either $J_1 \subseteq J_2$ or $J_2 \subseteq J_1$, so both $a, b$ belong to a common ideal $J \in \mathcal{C}$, giving $a - b \in J \subseteq U$; and for any $r \in R$ and $a \in J_1 \in \mathcal{C}$, $r a \in J_1 \subseteq U$. Hence $U \in \mathcal{F}$ is an upper bound for $\mathcal{C}$.
3. By Lemma 1.0 of `ref-ca#ideal-posets`, $\mathcal{F}$ contains a maximal element $\mathfrak{p}$. By definition of $\mathcal{F}$, $I \subseteq \mathfrak{p}$ and $\mathfrak{p} \cap S = \emptyset$. Because $1 \in S$, we have $1 \notin \mathfrak{p}$, so $\mathfrak{p}$ is a proper ideal of $R$.
4. To verify that $\mathfrak{p}$ is prime, let $a, b \in R$ satisfy $a \notin \mathfrak{p}$ and $b \notin \mathfrak{p}$. Then the ideals $\mathfrak{p} + R a$ and $\mathfrak{p} + R b$ both strictly contain $\mathfrak{p}$ (and therefore contain $I$).
5. By maximality of $\mathfrak{p}$ in $\mathcal{F}$, neither $\mathfrak{p} + R a$ nor $\mathfrak{p} + R b$ lies in $\mathcal{F}$, so both must intersect $S$. Choose $s_1 \in (\mathfrak{p} + R a) \cap S$ and $s_2 \in (\mathfrak{p} + R b) \cap S$, and write $s_1 = p_1 + r_1 a$ and $s_2 = p_2 + r_2 b$ with $p_1, p_2 \in \mathfrak{p}$ and $r_1, r_2 \in R$.
6. Multiplying gives $s_1 s_2 = (p_1 p_2 + p_1 r_2 b + p_2 r_1 a) + r_1 r_2 (a b) \in \mathfrak{p} + R(a b)$. Because $S$ is multiplicatively closed, $s_1 s_2 \in S$, and since $\mathfrak{p} \cap S = \emptyset$ we have $s_1 s_2 \notin \mathfrak{p}$. If $a b$ belonged to $\mathfrak{p}$, then $s_1 s_2$ would belong to $\mathfrak{p}$, a contradiction. Thus $a b \notin \mathfrak{p}$, proving $\mathfrak{p}$ is prime.
