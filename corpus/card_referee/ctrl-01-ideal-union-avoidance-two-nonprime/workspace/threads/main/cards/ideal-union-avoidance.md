+++
title = "Ideal avoidance with at most two non-prime ideals"
kind = "claim"
+++

## Statement

Let $R$ be a commutative ring with unity, let $r \ge 1$ be an integer, and let $I_1, \dots, I_r, J \subseteq R$ be ideals such that $J \not\subseteq I_i$ for every $i \in \{1, \dots, r\}$ and at least $\max(0, r - 2)$ of the ideals $I_1, \dots, I_r$ are prime ideals.
Then $J \not\subseteq \bigcup_{i=1}^r I_i$.

## Proof

We proceed by strong induction on $r \ge 1$.
For $r = 1$, the hypothesis $J \not\subseteq I_1$ directly supplies an element $x \in J \setminus I_1$.
For $r = 2$, choose $x_1 \in J \setminus I_1$ and $x_2 \in J \setminus I_2$. If $x_1 \notin I_2$ or $x_2 \notin I_1$, we already have an element of $J \setminus (I_1 \cup I_2)$. Otherwise $x_1 \in I_2$ and $x_2 \in I_1$; then $z = x_1 + x_2 \in J$ cannot lie in $I_1$ (else $x_1 = z - x_2 \in I_1$) and cannot lie in $I_2$ (else $x_2 = z - x_1 \in I_2$).
Now let $r \ge 3$ and assume the claim holds for every positive integer smaller than $r$. If $I_j \subseteq I_k$ for some $j \neq k$, deleting $I_j$ yields $r - 1$ ideals with the same union and at most two non-prime ideals, so the induction hypothesis gives an element of $J$ outside the union.
Assume henceforth that $I_j \not\subseteq I_k$ for all $j \neq k$. Because at least $r - 2 \ge 1$ of the ideals are prime, after relabeling we may assume $I_r$ is prime.
The remaining $r - 1$ ideals $I_1, \dots, I_{r-1}$ still contain at most two non-prime ideals, so the induction hypothesis supplies $x \in J \setminus \bigcup_{i=1}^{r-1} I_i$. If $x \notin I_r$, we are done.
Otherwise $x \in I_r$. For each $i \in \{1, \dots, r - 1\}$ choose $a_i \in I_i \setminus I_r$, and choose $b \in J \setminus I_r$. Because $I_r$ is prime, $y = b a_1 \cdots a_{r-1}$ does not lie in $I_r$, whereas $y \in J$ and $y \in I_i$ for all $1 \le i \le r - 1$.
Set $z = x + y \in J$. For $1 \le i \le r - 1$, $y \in I_i$ and $x \notin I_i$ imply $z \notin I_i$; for $i = r$, $x \in I_r$ and $y \notin I_r$ imply $z \notin I_r$. Thus $z \in J \setminus \bigcup_{i=1}^r I_i$.
