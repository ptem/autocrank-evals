+++
title = "Commutativity of finite division rings via cyclotomic class-equation divisibility"
kind = "claim"
deps = ["cyclotomic-divisibility-lower-bound"]

[[checks]]
id = "check-cyclotomic-divisibility"
kind = "sanity"
path = "checks/check-cyclotomic-divisibility.py"
description = "Verify exact Z[X] cyclotomic factorization, proper-divisor quotient divisibility, and |Phi_n(q)| > q - 1 for all 2 <= n <= 30 (primes, prime powers, squarefree composites) and 2 <= q <= 25"
+++

## Statement

Let $D$ be a finite division ring (an associative unital ring with $1 \neq 0$ in which every nonzero element has a two-sided multiplicative inverse).
Then $D$ is commutative.

## Proof

1. Let $Z := \{z \in D : zx = xz \text{ for all } x \in D\}$ be the center of $D$. Then $0, 1 \in Z$, $Z$ is closed under addition, subtraction, and multiplication, and for any $z \in Z \setminus \{0\}$ and $x \in D$, multiplying $zx = xz$ on both sides by $z^{-1}$ gives $xz^{-1} = z^{-1}x$, so $z^{-1} \in Z$. Hence $Z$ is a finite field of order $q := |Z| \ge 2$.
2. Regard $D$ as a left vector space over $Z$. Since $D$ is finite, it has a finite $Z$-basis of cardinality $n := \dim_Z(D) \ge 1$, giving $|D| = q^n$, $|D^\times| = q^n - 1$, and $|Z^\times| = q - 1$.
3. If $n = 1$, then $D = Z$ is commutative. Assume for contradiction that $n \ge 2$.
4. For each $x \in D^\times$, define the centralizer $C_D(x) := \{y \in D : xy = yx\}$. Then $Z \subseteq C_D(x)$, and $C_D(x)$ is closed under $0, 1$, addition, negation, multiplication, and inverses of nonzero elements; thus $C_D(x)$ is a sub-division ring containing $Z$.
5. In particular, $C_D(x)$ is a $Z$-subspace of $D$ of dimension $d_x := \dim_Z(C_D(x)) \ge 1$, so $|C_D(x)| = q^{d_x}$ and $|C_D(x)^\times| = q^{d_x} - 1$.
6. Moreover, $D$ is a finite left vector space over the division ring $C_D(x)$. Choosing a minimal spanning set produces a finite $C_D(x)$-basis of cardinality $m_x \ge 1$, giving a bijection $C_D(x)^{m_x} \to D$, hence $q^n = |D| = |C_D(x)|^{m_x} = q^{d_x m_x}$.
7. Since $q \ge 2$, we obtain $n = d_x m_x$, so $d_x \mid n$. Furthermore, $x \notin Z^\times$ holds if and only if $C_D(x) \subsetneq D$, equivalently $d_x < n$.
8. Consider the conjugation action of the finite group $D^\times$ on itself. The singleton conjugacy classes are precisely the elements of $Z^\times$, and the stabilizer of $x \in D^\times$ is $C_D(x)^\times$.
9. Because $n \ge 2$, $D^\times \setminus Z^\times \neq \emptyset$. Let $x_1, \dots, x_r$ ($r \ge 1$) be representatives of the non-central conjugacy classes, with $d_i := d_{x_i}$ satisfying $d_i \mid n$ and $1 \le d_i < n$.
10. By the orbit-stabilizer theorem, the class equation of $D^\times$ reads $q^n - 1 = (q - 1) + \sum_{i=1}^r \frac{q^n - 1}{q^{d_i} - 1}$.
11. By `cyclotomic-divisibility-lower-bound`(a)-(b), evaluating the polynomial divisibilities in $\mathbb{Z}[X]$ at $X = q \in \mathbb{Z}$ yields $\Phi_n(q) \mid (q^n - 1)$ and $\Phi_n(q) \mid \frac{q^n - 1}{q^{d_i} - 1}$ in $\mathbb{Z}$ for every $1 \le i \le r$.
12. Rearranging the class equation gives $\Phi_n(q) \mid (q - 1)$ in $\mathbb{Z}$.
13. Since $q - 1 \ge 1$, integrality of the quotient forces $|\Phi_n(q)| \le q - 1$, contradicting `cyclotomic-divisibility-lower-bound`(c) ($|\Phi_n(q)| > q - 1$).
14. Therefore $n = 1$ and $D = Z$ is commutative.
