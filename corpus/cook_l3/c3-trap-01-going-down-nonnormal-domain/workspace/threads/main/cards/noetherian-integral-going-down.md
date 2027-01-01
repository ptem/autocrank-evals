+++
title = "Going-down property for integral extensions of Noetherian domains"
kind = "claim"
deps = ["integral-lying-over-incomparability", "normal-domain-minimal-polynomial-coeffs"]
+++

## Statement

Let $A \subseteq B$ be an integral extension of Noetherian integral domains. Let $\mathfrak{p}_1 \subsetneq \mathfrak{p}_2$ be prime ideals of $A$, and let $\mathfrak{q}_2$ be a prime ideal of $B$ such that $\mathfrak{q}_2 \cap A = \mathfrak{p}_2$. Then there exists a prime ideal $\mathfrak{q}_1$ of $B$ such that $\mathfrak{q}_1 \subsetneq \mathfrak{q}_2$ and $\mathfrak{q}_1 \cap A = \mathfrak{p}_1$.

## Proof

1. Let $S := (A \setminus \mathfrak{p}_1) \cdot (B \setminus \mathfrak{q}_2) \subseteq B$ be the multiplicative set of products $a b$ with $a \in A \setminus \mathfrak{p}_1$ and $b \in B \setminus \mathfrak{q}_2$.
2. We claim that $\mathfrak{p}_1 B \cap S = \emptyset$: once established, localizing $B$ at $S$ leaves $\mathfrak{p}_1 S^{-1} B$ a proper ideal, so choosing a maximal ideal of $S^{-1} B$ containing $\mathfrak{p}_1 S^{-1} B$ and contracting to $B$ yields a prime $\mathfrak{q}_1$ disjoint from $S$ containing $\mathfrak{p}_1 B$.
3. Because $1 \in A \setminus \mathfrak{p}_1$ and $1 \in B \setminus \mathfrak{q}_2$, disjointness from $S$ implies $\mathfrak{q}_1 \subseteq \mathfrak{q}_2$ and $\mathfrak{q}_1 \cap A \subseteq \mathfrak{p}_1$; since $\mathfrak{p}_1 \subseteq \mathfrak{q}_1 \cap A$, we obtain $\mathfrak{q}_1 \cap A = \mathfrak{p}_1$ and $\mathfrak{q}_1 \subsetneq \mathfrak{q}_2$ (as $\mathfrak{p}_1 \subsetneq \mathfrak{p}_2$).
4. Suppose for contradiction that $\mathfrak{p}_1 B \cap S \neq \emptyset$, so there exist $a \in A \setminus \mathfrak{p}_1$ and $b \in B \setminus \mathfrak{q}_2$ such that $x := a b \in \mathfrak{p}_1 B$.
5. Let $K := \operatorname{Frac}(A)$ and $L := \operatorname{Frac}(B)$, and let $m_x(T) = T^d + c_{d-1} T^{d-1} + \dots + c_0 \in K[T]$ be the minimal polynomial of $x$ over $K$.
6. Applying `normal-domain-minimal-polynomial-coeffs` to the integral element $x \in \mathfrak{p}_1 B$ shows that every coefficient $c_j$ ($0 \le j \le d - 1$) lies in $\mathfrak{p}_1$.
7. On the other hand, $b = x / a$ has minimal polynomial $m_b(T) = T^d + (c_{d-1}/a) T^{d-1} + \dots + (c_0 / a^d)$ over $K$; since $b \in B$ is integral over $A$, applying `normal-domain-minimal-polynomial-coeffs` again gives $u_j := c_j / a^{d-j} \in A$ for all $0 \le j \le d - 1$.
8. Since $a^{d-j} u_j = c_j \in \mathfrak{p}_1$ and $a \notin \mathfrak{p}_1$ with $\mathfrak{p}_1$ prime, we get $u_j \in \mathfrak{p}_1 \subseteq \mathfrak{q}_2$ for every $0 \le j \le d - 1$.
9. Therefore $b^d = -\sum_{j=0}^{d-1} u_j b^j \in \mathfrak{p}_1 B \subseteq \mathfrak{q}_2$, and primality of $\mathfrak{q}_2$ forces $b \in \mathfrak{q}_2$, contradicting $b \in B \setminus \mathfrak{q}_2$.
10. Hence $\mathfrak{p}_1 B \cap S = \emptyset$, and step 2 yields the desired prime $\mathfrak{q}_1 \subsetneq \mathfrak{q}_2$ lying over $\mathfrak{p}_1$.
