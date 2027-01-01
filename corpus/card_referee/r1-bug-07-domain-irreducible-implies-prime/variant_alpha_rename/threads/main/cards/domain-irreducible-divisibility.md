+++
title = "Primality of irreducible elements in an integral domain"
kind = "claim"
+++

## Statement

Let $D$ be an integral domain (a commutative ring with multiplicative identity $1 \neq 0$ and no nonzero zero divisors), and let $q \in D$ be an irreducible element (meaning $q \neq 0$, $q$ is not a unit, and whenever $q = mn$ in $D$, either $m$ or $n$ is a unit). Then $q$ is prime: for all $u, v \in D$, if $q \mid uv$, then $q \mid u$ or $q \mid v$.

## Proof

1. Let $u, v \in D$ satisfy $q \mid uv$, so there exists $k \in D$ with $uv = q k$.
2. If $q \mid u$, then the desired disjunction holds immediately and there is nothing left to prove.
3. Assume therefore that $q \nmid u$; we aim to prove that $q \mid v$.
4. Let $w \in D$ be any common divisor of $q$ and $u$, so $q = w t$ and $u = w z$ for some $t, z \in D$.
5. Because $q$ is irreducible in $D$, the factorization $q = w t$ implies that either $w$ is a unit in $D$ or $t$ is a unit in $D$.
6. Suppose for contradiction that $t$ is a unit in $D$, with multiplicative inverse $t^{-1} \in D$.
7. Multiplying $q = w t$ by $t^{-1}$ yields $w = q t^{-1}$.
8. Substituting Step 7 into $u = w z$ gives $u = q (t^{-1} z)$, which means $q \mid u$, contradicting Step 3.
9. Hence $t$ cannot be a unit, so Step 5 forces $w$ to be a unit in $D$.
10. We have thus established that every common divisor of $q$ and $u$ in $D$ is a unit.
11. Since $q$ and $u$ share no non-unit common divisors in $D$, there exist elements $x, y \in D$ satisfying the linear combination identity $x q + y u = 1$.
12. Multiply both sides of Step 11 by $v$ to obtain $x q v + y u v = v$.
13. Substitute the hypothesis $u v = q k$ from Step 1 into the second term: $x q v + y (q k) = v$.
14. Factor out $q$ using commutativity and distributivity in $D$: $q (x v + y k) = v$.
15. Since $x v + y k$ belongs to $D$, Step 14 shows directly that $q \mid v$.
16. Combining Steps 2 and 15 shows that $q \mid u$ or $q \mid v$ whenever $q \mid uv$.
17. Therefore every irreducible element $q$ in an integral domain $D$ is prime.
