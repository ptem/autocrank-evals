+++
title = "Contraction and re-localization of symbolic powers of a prime ideal"
kind = "lemma"
+++

## Statement

Let $A$ be a commutative ring with $1$, let $\mathfrak{Q} \subset A$ be a prime ideal, and let $\phi : A \to A_\mathfrak{Q}$ be the canonical localization homomorphism ($a \mapsto a/1$). For each integer $n \ge 1$, define the $n$-th symbolic power $\mathfrak{Q}^{(n)} := \phi^{-1}(\mathfrak{Q}^n A_\mathfrak{Q}) \subseteq A$. Then:
1. $\mathfrak{Q}^{(1)} \supseteq \mathfrak{Q}^{(2)} \supseteq \dots$ is a descending chain of ideals of $A$.
2. For every $n \ge 1$, the localized ideal $(\mathfrak{Q}^{(n)})_\mathfrak{Q}$ in $A_\mathfrak{Q}$ equals $\mathfrak{Q}^n A_\mathfrak{Q}$.
3. If $r, x \in A$ satisfy $r x \in \mathfrak{Q}^{(n)}$ and $x \notin \mathfrak{Q}$, then $r \in \mathfrak{Q}^{(n)}$.

## Proof

1. For part (1), because $\mathfrak{Q}^{n+1} A_\mathfrak{Q} \subseteq \mathfrak{Q}^n A_\mathfrak{Q}$ and $\phi$ is a ring homomorphism, their preimages satisfy $\mathfrak{Q}^{(n+1)} = \phi^{-1}(\mathfrak{Q}^{n+1} A_\mathfrak{Q}) \subseteq \phi^{-1}(\mathfrak{Q}^n A_\mathfrak{Q}) = \mathfrak{Q}^{(n)}$, and each is an ideal of $A$.
2. For part (2), first note that for every $a \in \mathfrak{Q}^{(n)}$ and $s \in A \setminus \mathfrak{Q}$, we have $a/1 = \phi(a) \in \mathfrak{Q}^n A_\mathfrak{Q}$, so $a/s = (1/s) \phi(a) \in \mathfrak{Q}^n A_\mathfrak{Q}$; hence $(\mathfrak{Q}^{(n)})_\mathfrak{Q} \subseteq \mathfrak{Q}^n A_\mathfrak{Q}$.
3. Conversely, take an arbitrary element $z \in \mathfrak{Q}^n A_\mathfrak{Q}$. Write $z$ as a finite sum $\sum_j (b_j / s_j)$ with $b_j \in \mathfrak{Q}^n$ and $s_j \in A \setminus \mathfrak{Q}$; taking a common denominator $s := \prod_j s_j \in A \setminus \mathfrak{Q}$ expresses $z = a / s$ with $a \in \mathfrak{Q}^n$.
4. Since $a \in \mathfrak{Q}^n$ implies $\phi(a) = a/1 \in \mathfrak{Q}^n A_\mathfrak{Q}$, we have $a \in \mathfrak{Q}^{(n)}$ and hence $z = a / s \in (\mathfrak{Q}^{(n)})_\mathfrak{Q}$.
5. Combining both inclusions gives $(\mathfrak{Q}^{(n)})_\mathfrak{Q} = \mathfrak{Q}^n A_\mathfrak{Q}$.
6. For part (3), suppose $r x \in \mathfrak{Q}^{(n)}$ with $x \notin \mathfrak{Q}$. Then $\phi(r) \phi(x) = \phi(r x) \in \mathfrak{Q}^n A_\mathfrak{Q}$.
7. Because $x \notin \mathfrak{Q}$, the image $\phi(x) = x/1$ is a unit in the localized ring $A_\mathfrak{Q}$ with inverse $1/x$.
8. Multiplying $\phi(r) \phi(x) \in \mathfrak{Q}^n A_\mathfrak{Q}$ by $1/x \in A_\mathfrak{Q}$ gives $\phi(r) \in \mathfrak{Q}^n A_\mathfrak{Q}$, hence $r \in \phi^{-1}(\mathfrak{Q}^n A_\mathfrak{Q}) = \mathfrak{Q}^{(n)}$.
