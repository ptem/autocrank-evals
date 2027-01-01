+++
title = "Factorial congruence characterization of prime integers"
kind = "claim"

[[checks]]
id = "check-factorial-primality"
kind = "falsification"
path = "checks/check-factorial-primality.py"
desc = "Verify (n - 1)! == -1 (mod n) iff n is prime for all 2 <= n <= 400"
+++

## Statement

An integer $n \ge 2$ is prime if and only if $(n - 1)! \equiv -1 \pmod{n}$.

## Proof

1. We prove the forward implication first: assume that $n \ge 2$ is prime.
2. If $n = 2$, then $(2 - 1)! = 1! = 1 \equiv -1 \pmod{2}$, so the congruence holds directly.
3. Assume henceforth that $n \ge 3$ is an odd prime, so the ring $\mathbb{Z}/n\mathbb{Z}$ is a finite field.
4. For every integer $a \in \{1, 2, \dots, n - 1\}$, $\gcd(a, n) = 1$, so there exists a unique integer $a' \in \{1, 2, \dots, n - 1\}$ satisfying $a a' \equiv 1 \pmod{n}$.
5. Determine which elements satisfy $a' = a$, i.e., $a^2 \equiv 1 \pmod{n}$.
6. The congruence $a^2 \equiv 1 \pmod{n}$ is equivalent to $n \mid (a^2 - 1) = (a - 1)(a + 1)$.
7. Because $n$ is prime, $n \mid (a - 1)(a + 1)$ implies $n \mid (a - 1)$ or $n \mid (a + 1)$.
8. Within the range $1 \le a \le n - 1$, the only solutions are $a = 1$ and $a = n - 1$ (which are distinct because $n \ge 3$).
9. Consequently, for every $a$ in the set $S := \{2, 3, \dots, n - 2\}$, its unique inverse $a'$ also lies in $S$ and satisfies $a' \neq a$.
10. Moreover, $(a')' = a$, so $S$ partitions into $(n - 3)/2$ disjoint unordered pairs $\{a, a'\}$ whose product satisfies $a a' \equiv 1 \pmod{n}$.
11. Multiplying all elements of $S$ together gives $\prod_{a=2}^{n-2} a \equiv 1^{(n-3)/2} = 1 \pmod{n}$ (including $S = \emptyset$ when $n = 3$, where the empty product is $1$).
12. Multiplying by the remaining factors $1$ and $n - 1$ yields $(n - 1)! = 1 \cdot \left(\prod_{a=2}^{n-2} a\right) \cdot (n - 1) \equiv n - 1 \equiv -1 \pmod{n}$.
13. Now prove the converse by contraposition: suppose $n \ge 2$ is composite.
14. Then there exist integers $a, b$ with $1 < a < n$ and $1 < b < n$ such that $n = ab$.
15. Since $1 < a \le n - 1$, the integer $a$ appears as one of the factors in $(n - 1)! = 1 \cdot 2 \cdots (n - 1)$, so $a \mid (n - 1)!$.
16. Suppose for contradiction that $(n - 1)! \equiv -1 \pmod{n}$; then $n \mid ((n - 1)! + 1)$, and because $a \mid n$, transitivity of divisibility gives $a \mid ((n - 1)! + 1)$.
17. Combining $a \mid (n - 1)!$ (Step 15) with $a \mid ((n - 1)! + 1)$ (Step 16) forces $a \mid (((n - 1)! + 1) - (n - 1)!) = 1$, contradicting $a > 1$; hence $(n - 1)! \not\equiv -1 \pmod{n}$.
