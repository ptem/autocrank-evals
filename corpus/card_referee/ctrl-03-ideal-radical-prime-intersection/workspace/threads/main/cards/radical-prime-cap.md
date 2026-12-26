+++
title = "Characterization of the radical of an ideal as an intersection of prime ideals"
kind = "claim"
+++

## Statement

Let $R$ be a commutative ring with unity and let $I \subseteq R$ be an ideal.
Then $\sqrt{I} = \{x \in R : x^n \in I \text{ for some integer } n \ge 1\}$ equals $\bigcap_{\mathfrak{p} \supseteq I} \mathfrak{p}$, the intersection of all prime ideals of $R$ containing $I$ (with the empty intersection of subsets of $R$ understood as $R$).

## Proof

Let $x \in \sqrt{I}$, so $x^n \in I$ for some $n \ge 1$. For any prime ideal $\mathfrak{p} \supseteq I$, we have $x^n \in \mathfrak{p}$; inducting on $n$ via primality gives $x \in \mathfrak{p}$. Thus $\sqrt{I} \subseteq \bigcap_{\mathfrak{p} \supseteq I} \mathfrak{p}$ (including when the intersection is empty).
Conversely, suppose $x \in R \setminus \sqrt{I}$, and put $S = \{1, x, x^2, \dots\}$. Then $I \cap S = \emptyset$: if $1 \in I$ then $I = R$ and $x^1 \in I$, while $x^n \in I$ ($n \ge 1$) contradicts $x \notin \sqrt{I}$.
Let $\Sigma$ be the poset of all ideals $K \subseteq R$ with $I \subseteq K$ and $K \cap S = \emptyset$, ordered by inclusion. Since $I \in \Sigma$, $\Sigma$ is nonempty, and the union of any nonempty chain in $\Sigma$ belongs to $\Sigma$.
By Zorn's lemma, $\Sigma$ has a maximal element $\mathfrak{p}$. Because $1 \in S$ and $x \in S$, we have $1 \notin \mathfrak{p}$ (so $\mathfrak{p}$ is proper) and $x \notin \mathfrak{p}$.
Let $a, b \in R \setminus \mathfrak{p}$. Then $\mathfrak{p} + (a)$ and $\mathfrak{p} + (b)$ strictly contain $\mathfrak{p}$, so by maximality of $\mathfrak{p}$ in $\Sigma$, there exist integers $m, k \ge 0$ with $x^m \in \mathfrak{p} + (a)$ and $x^k \in \mathfrak{p} + (b)$.
Multiplying yields $x^{m+k} \in (\mathfrak{p} + (a))(\mathfrak{p} + (b)) \subseteq \mathfrak{p} + (ab)$. If $ab \in \mathfrak{p}$, then $x^{m+k} \in \mathfrak{p} \cap S$, a contradiction. Thus $ab \notin \mathfrak{p}$, so $\mathfrak{p}$ is prime, contains $I$, and avoids $x$.
