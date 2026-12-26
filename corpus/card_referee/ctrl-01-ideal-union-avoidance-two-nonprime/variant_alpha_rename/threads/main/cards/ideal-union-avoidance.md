+++
title = "Ideal avoidance with at most two non-prime ideals"
kind = "claim"
+++

## Statement

Let $A$ be a commutative ring with unity, let $m \ge 1$ be an integer, and let $\mathfrak{a}_1, \dots, \mathfrak{a}_m, \mathfrak{b} \subseteq A$ be ideals such that $\mathfrak{b} \not\subseteq \mathfrak{a}_i$ for every $i \in \{1, \dots, m\}$ and at least $\max(0, m - 2)$ of the ideals $\mathfrak{a}_1, \dots, \mathfrak{a}_m$ are prime ideals.
Then $\mathfrak{b} \not\subseteq \bigcup_{i=1}^m \mathfrak{a}_i$.

## Proof

We proceed by strong induction on $m \ge 1$.
For $m = 1$, the hypothesis $\mathfrak{b} \not\subseteq \mathfrak{a}_1$ directly supplies an element $u \in \mathfrak{b} \setminus \mathfrak{a}_1$.
For $m = 2$, choose $u_1 \in \mathfrak{b} \setminus \mathfrak{a}_1$ and $u_2 \in \mathfrak{b} \setminus \mathfrak{a}_2$. If $u_1 \notin \mathfrak{a}_2$ or $u_2 \notin \mathfrak{a}_1$, we already have an element of $\mathfrak{b} \setminus (\mathfrak{a}_1 \cup \mathfrak{a}_2)$. Otherwise $u_1 \in \mathfrak{a}_2$ and $u_2 \in \mathfrak{a}_1$; then $w = u_1 + u_2 \in \mathfrak{b}$ cannot lie in $\mathfrak{a}_1$ (else $u_1 = w - u_2 \in \mathfrak{a}_1$) and cannot lie in $\mathfrak{a}_2$ (else $u_2 = w - u_1 \in \mathfrak{a}_2$).
Now let $m \ge 3$ and assume the claim holds for every positive integer smaller than $m$. If $\mathfrak{a}_j \subseteq \mathfrak{a}_k$ for some $j \neq k$, deleting $\mathfrak{a}_j$ yields $m - 1$ ideals with the same union and at most two non-prime ideals, so the induction hypothesis gives an element of $\mathfrak{b}$ outside the union.
Assume henceforth that $\mathfrak{a}_j \not\subseteq \mathfrak{a}_k$ for all $j \neq k$. Because at least $m - 2 \ge 1$ of the ideals are prime, after relabeling we may assume $\mathfrak{a}_m$ is prime.
The remaining $m - 1$ ideals $\mathfrak{a}_1, \dots, \mathfrak{a}_{m-1}$ still contain at most two non-prime ideals, so the induction hypothesis supplies $u \in \mathfrak{b} \setminus \bigcup_{i=1}^{m-1} \mathfrak{a}_i$. If $u \notin \mathfrak{a}_m$, we are done.
Otherwise $u \in \mathfrak{a}_m$. For each $i \in \{1, \dots, m - 1\}$ choose $c_i \in \mathfrak{a}_i \setminus \mathfrak{a}_m$, and choose $d \in \mathfrak{b} \setminus \mathfrak{a}_m$. Because $\mathfrak{a}_m$ is prime, $v = d c_1 \cdots c_{m-1}$ does not lie in $\mathfrak{a}_m$, whereas $v \in \mathfrak{b}$ and $v \in \mathfrak{a}_i$ for all $1 \le i \le m - 1$.
Set $w = u + v \in \mathfrak{b}$. For $1 \le i \le m - 1$, $v \in \mathfrak{a}_i$ and $u \notin \mathfrak{a}_i$ imply $w \notin \mathfrak{a}_i$; for $i = m$, $u \in \mathfrak{a}_m$ and $v \notin \mathfrak{a}_m$ imply $w \notin \mathfrak{a}_m$. Thus $w \in \mathfrak{b} \setminus \bigcup_{i=1}^m \mathfrak{a}_i$.
