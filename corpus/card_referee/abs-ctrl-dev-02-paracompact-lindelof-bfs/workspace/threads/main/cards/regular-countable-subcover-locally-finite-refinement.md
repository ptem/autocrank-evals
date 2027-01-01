+++
title = "Locally finite open refinements in regular spaces with countable subcovers"
kind = "claim"
sources = ["ref-top#reg-def", "ref-aux#bg-metric", "ref-aux#compact-appendix"]
+++

## Statement

Let $X$ be a regular topological space (not required to be $T_1$) in which every open cover admits a countable subcover. Then every open cover $\mathcal{U}$ of $X$ admits a locally finite open refinement (an open cover $\mathcal{O}$ of $X$ such that every $O \in \mathcal{O}$ is contained in some $U \in \mathcal{U}$ and every $x \in X$ has an open neighborhood intersecting only finitely many members of $\mathcal{O}$).

## Proof

1. Let $\mathcal{U}$ be any open cover of $X$. For each $x \in X$, choose an open set $U_x \in \mathcal{U}$ containing $x$. By Definition 1.1 of `ref-top#reg-def` (regularity), there exists an open neighborhood $W_x$ of $x$ whose closure satisfies $x \in W_x \subseteq \overline{W_x} \subseteq U_x$.
2. The family $\{W_x : x \in X\}$ is an open cover of $X$. By hypothesis, it admits a countable subcover $\{W_n\}_{n \in I}$ where $I = \{1, \dots, N\}$ (finite) or $I = \mathbb{Z}_{\ge 1}$, with corresponding sets $U_n \in \mathcal{U}$ satisfying $\overline{W_n} \subseteq U_n$ for every $n \in I$.
3. If $I$ is finite, then $\{U_n : n \in I\}$ is already a finite (hence locally finite) open refinement of $\mathcal{U}$. Assume henceforth that $I = \mathbb{Z}_{\ge 1}$.
4. For each $n \ge 1$, define $O_n := U_n \setminus \bigcup_{k=1}^{n-1} \overline{W_k}$ (with the empty union for $n = 1$, so $O_1 = U_1$). Each finite union $\bigcup_{k=1}^{n-1} \overline{W_k}$ is closed in $X$, so every $O_n$ is open, and manifestly $O_n \subseteq U_n \in \mathcal{U}$.
5. To check that $\mathcal{O} := \{O_n : n \ge 1\}$ covers $X$, fix $x \in X$. Since $\{W_n\}_{n \ge 1}$ covers $X$ and $W_n \subseteq \overline{W_n}$, the set $\{n \ge 1 : x \in \overline{W_n}\}$ is nonempty; let $m \ge 1$ be its least element. Then $x \notin \overline{W_k}$ for all $k < m$, while $x \in \overline{W_m} \subseteq U_m$, so $x \in O_m$.
6. To check that $\mathcal{O}$ is locally finite, fix $x \in X$. Because $\{W_n\}_{n \ge 1}$ covers $X$, choose an index $N \ge 1$ with $x \in W_N$. Then $W_N$ is an open neighborhood of $x$, and for every $n > N$ we have $W_N \subseteq \overline{W_N} \subseteq \bigcup_{k=1}^{n-1} \overline{W_k}$, which is disjoint from $O_n = U_n \setminus \bigcup_{k=1}^{n-1} \overline{W_k}$. Hence $W_N \cap O_n = \emptyset$ for all $n > N$, so $W_N$ meets at most the $N$ sets $O_1, \dots, O_N$.
