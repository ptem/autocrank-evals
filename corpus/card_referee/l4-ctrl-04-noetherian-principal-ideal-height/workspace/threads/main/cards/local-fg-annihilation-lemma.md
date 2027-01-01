+++
title = "Vanishing of finitely generated modules stabilized by the maximal ideal of a local ring"
kind = "lemma"
+++

## Statement

Let $(A, \mathfrak{m})$ be a commutative local ring with unique maximal ideal $\mathfrak{m}$, and let $M$ be a finitely generated $A$-module. If $M = \mathfrak{m} M$, then $M = 0$.

## Proof

1. Suppose for contradiction that $M \neq 0$, and let $u_1, \dots, u_r \in M$ ($r \ge 1$) be a generating set of $M$ over $A$ of minimum cardinality $r$.
2. Because $M = \mathfrak{m} M$, we can express $u_r \in \mathfrak{m} M$ as $u_r = \sum_{j=1}^r a_j u_j$ for some elements $a_1, \dots, a_r \in \mathfrak{m}$.
3. Rearranging this equation puts the $u_r$ terms together: $(1 - a_r) u_r = \sum_{j=1}^{r-1} a_j u_j$ (with the right-hand side equal to $0$ when $r = 1$).
4. Because $(A, \mathfrak{m})$ is local and $a_r \in \mathfrak{m}$, the element $1 - a_r$ cannot lie in $\mathfrak{m}$ (otherwise $1 = (1 - a_r) + a_r \in \mathfrak{m}$).
5. Since $\mathfrak{m}$ is the unique maximal ideal of $A$, every element outside $\mathfrak{m}$ is a unit in $A$; hence $1 - a_r \in A^\times$.
6. Multiplying step 3 by $(1 - a_r)^{-1}$ yields $u_r = \sum_{j=1}^{r-1} (1 - a_r)^{-1} a_j u_j$.
7. If $r = 1$, this gives $u_1 = 0$, contradicting $M \neq 0$; if $r \ge 2$, this shows $u_1, \dots, u_{r-1}$ already generate $M$, contradicting the minimality of $r$.
8. Therefore $M = 0$.
