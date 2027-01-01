+++
title = "Primality of irreducible elements in an integral domain"
kind = "claim"
+++

## Statement

Let $R$ be an integral domain (a commutative ring with multiplicative identity $1 \neq 0$ and no nonzero zero divisors), and let $\pi \in R$ be an irreducible element (meaning $\pi \neq 0$, $\pi$ is not a unit, and whenever $\pi = xy$ in $R$, either $x$ or $y$ is a unit). Then $\pi$ is prime: for all $a, b \in R$, if $\pi \mid ab$, then $\pi \mid a$ or $\pi \mid b$.

## Proof

1. Let $a, b \in R$ satisfy $\pi \mid ab$, so there exists $c \in R$ with $ab = \pi c$.
2. If $\pi \mid a$, then the desired disjunction holds immediately and there is nothing left to prove.
3. Assume therefore that $\pi \nmid a$; we aim to prove that $\pi \mid b$.
4. Let $d \in R$ be any common divisor of $\pi$ and $a$, so $\pi = d u$ and $a = d v$ for some $u, v \in R$.
5. Because $\pi$ is irreducible in $R$, the factorization $\pi = d u$ implies that either $d$ is a unit in $R$ or $u$ is a unit in $R$.
6. Suppose for contradiction that $u$ is a unit in $R$, with multiplicative inverse $u^{-1} \in R$.
7. Multiplying $\pi = d u$ by $u^{-1}$ yields $d = \pi u^{-1}$.
8. Substituting Step 7 into $a = d v$ gives $a = \pi (u^{-1} v)$, which means $\pi \mid a$, contradicting Step 3.
9. Hence $u$ cannot be a unit, so Step 5 forces $d$ to be a unit in $R$.
10. We have thus established that every common divisor of $\pi$ and $a$ in $R$ is a unit.
11. Since $\pi$ and $a$ share no non-unit common divisors in $R$, there exist elements $r, s \in R$ satisfying the linear combination identity $r \pi + s a = 1$.
12. Multiply both sides of Step 11 by $b$ to obtain $r \pi b + s a b = b$.
13. Substitute the hypothesis $a b = \pi c$ from Step 1 into the second term: $r \pi b + s (\pi c) = b$.
14. Factor out $\pi$ using commutativity and distributivity in $R$: $\pi (r b + s c) = b$.
15. Since $r b + s c$ belongs to $R$, Step 14 shows directly that $\pi \mid b$.
16. Combining Steps 2 and 15 shows that $\pi \mid a$ or $\pi \mid b$ whenever $\pi \mid ab$.
17. Therefore every irreducible element $\pi$ in an integral domain $R$ is prime.
