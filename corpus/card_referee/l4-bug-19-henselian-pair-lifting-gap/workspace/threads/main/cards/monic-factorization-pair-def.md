+++
title = "Polynomial-factorization pairs and idempotent lifting"
kind = "definition"
+++

## Statement

Let $A$ be a commutative ring with $1$ and let $I \subseteq A$ be an ideal.
- The **Jacobson radical** $\operatorname{Jac}(A)$ is the intersection of all maximal ideals of $A$; equivalently, $a \in \operatorname{Jac}(A)$ if and only if $1 + a r$ is a unit in $A$ for every $r \in A$.
- The pair $(A, I)$ is called a **monic-factorization pair** if:
  (i) $I \subseteq \operatorname{Jac}(A)$; and
  (ii) whenever $f \in A[T]$ is a monic polynomial whose reduction $\bar{f} \in (A/I)[T]$ factors as $\bar{f} = \bar{g}_0 \bar{h}_0$ with monic polynomials $\bar{g}_0, \bar{h}_0 \in (A/I)[T]$ generating the unit ideal $(\bar{g}_0, \bar{h}_0) = (A/I)[T]$ (i.e., $\bar{g}_0$ and $\bar{h}_0$ are comaximal), there exist monic polynomials $g, h \in A[T]$ lifting $\bar{g}_0, \bar{h}_0$ modulo $I$ such that $f = g h$ in $A[T]$.
- An element $e$ of a commutative ring $B$ is an **idempotent** if $e^2 = e$. Write $\operatorname{Idem}(B)$ for the set of idempotents of $B$.
