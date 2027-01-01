+++
title = "Polynomial Root Bound in Commutative Domains"
kind = "claim"
deps = []
+++

## Statement
Let $R$ be a commutative integral domain and $f(x) \in R[x]$ a nonzero polynomial of degree $d \ge 0$. Then $f$ has at most $d$ roots in $R$.

## Proof
Proceed by induction on $d$. If $r \in R$ is a root, polynomial division over the commutative ring $R$ gives $f(x) = (x - r)q(x)$ with $\deg q = d - 1$; because $R$ has no zero divisors and evaluation at $s \in R$ is a ring homomorphism, any other root $s$ of $f$ is a root of $q$.
