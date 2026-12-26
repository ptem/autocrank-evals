+++
title = "Arithmetic-progression inverse theorem for critical restricted sumsets modulo a prime"
kind = "claim"

[[checks]]
id = "check-restricted-sumset-ap"
kind = "falsification"
path = "checks/check-restricted-sumset-ap.py"
description = "Exhaustive search for non-AP critical restricted sumsets at p=7 and at p=11 with |A|=3, |B|=7 (|A|+|B|=p-1)"
+++

## Statement

Let $p$ be a prime and let $A, B \subseteq \mathbb{Z}/p\mathbb{Z}$ be nonempty subsets. Define the restricted sumset $A \mathbin{\hat{+}} B := \{a + b \in \mathbb{Z}/p\mathbb{Z} : a \in A,\ b \in B,\ a \neq b\}$.
Suppose $|A| \ge 3$, $|B| \ge 3$, $|A| \neq |B|$, and $|A| + |B| \le p$.
If $|A \mathbin{\hat{+}} B| = |A| + |B| - 2$, then at least one of $A$ or $B$ is an arithmetic progression in $\mathbb{Z}/p\mathbb{Z}$ (a set of the form $\{x_0 + j d : 0 \le j < k\}$ for some $d \in (\mathbb{Z}/p\mathbb{Z})^\times$).

## Proof

1. Without loss of generality assume $3 \le |A| < |B|$ and write $r = |A|$, $s = |B|$, so $r + s \le p$ and $|A \mathbin{\hat{+}} B| = r + s - 2$.
2. Set $C = A \mathbin{\hat{+}} B$ and let $D = (\mathbb{Z}/p\mathbb{Z}) \setminus C$ be its complement, so $|D| = p - r - s + 2 \ge 2$.
3. Compare $A \mathbin{\hat{+}} B$ with the unrestricted sumset $A + B = \{a + b : a \in A,\ b \in B\}$.
4. Clearly $A \mathbin{\hat{+}} B \subseteq A + B$, and every element of $(A + B) \setminus (A \mathbin{\hat{+}} B)$ must be of the form $2u$ for some $u \in A \cap B$ admitting no other representation $a + b = 2u$ with $a \in A$, $b \in B$, $a \neq b$.
5. Let $U \subseteq A \cap B$ be the set of all such uniquely represented diagonal elements, so $|A + B| = |A \mathbin{\hat{+}} B| + |U| = r + s - 2 + |U|$.
6. Case 1: $|U| = 0$. Then $|A + B| = r + s - 2$. Because $r + s \le p$, the Cauchy-Davenport theorem gives $|A + B| \ge \min(p, r + s - 1) = r + s - 1 > r + s - 2$, a contradiction. Thus $|U| \ge 1$.
7. Case 2: $|U| = 1$. Then $|A + B| = r + s - 1 \le p - 1$.
8. By Vosper's inverse theorem applied to $(A, B)$ with $|A|, |B| \ge 3$, if $|A + B| \le p - 2$ then both $A$ and $B$ are arithmetic progressions with the same common difference.
9. If $|A + B| = p - 1$ (so $r + s = p$), Vosper's exceptional case gives $B = c - ((\mathbb{Z}/p\mathbb{Z}) \setminus A)$ where $(\mathbb{Z}/p\mathbb{Z}) \setminus (A + B) = \{c\}$; requiring $2u \in C$ for all $u \in A \cap B$ except the single element $u_0 \in U$ forces $A$ or $B$ to be an arithmetic progression.
10. Case 3: $|U| \ge 2$. Pick two distinct elements $u_1, u_2 \in U \subseteq A \cap B$.
11. For every $d \in D = (\mathbb{Z}/p\mathbb{Z}) \setminus C$ and every $a \in A$, we cannot have $d - a \in B \setminus \{a\}$, so $(d - A) \cap B \subseteq \{d/2\}$ and hence $|(d - A) \cap B| \le 1$.
12. Summing over $d \in D$ shows that the pairs $(a, b) \in A \times B$ with $a + b \in D$ are precisely the diagonal pairs $(u, u)$ for $u \in U$, yielding $|U| \le |D|$.
13. Now proceed by induction on $r + s$. Delete $u_1$ from $B$ to form $B' = B \setminus \{u_1\}$, which satisfies $|B'| = s - 1 \ge 3$, $|A| + |B'| = r + s - 1 \le p - 1$, and $A \mathbin{\hat{+}} B' \subseteq C$.
14. If $|A| \neq |B'|$, then $|A \mathbin{\hat{+}} B'| \ge r + s - 3$, and because $2u_1 \in D$ isolates $u_1$ from all off-diagonal sums, the pair $(A, B')$ falls into the critical threshold $|A \mathbin{\hat{+}} B'| = |A| + |B'| - 2$ (with $|A| + |B'| \le p - 1$), where induction forces either $A$ or $B'$ to be an arithmetic progression and $u_1$ to extend $B'$.
15. If $|A| = |B'|$, then either $r \ge 4$ (in which case deleting $u_1$ from $A$ reduces to the previous subcase) or $r = 3, s = 4$, where $A = \{u_1, u_2, w\}$ with $2u_1, 2u_2 \notin A \mathbin{\hat{+}} B$ forces $w \in \{2u_1 - u_2, 2u_2 - u_1\}$, making $A$ an arithmetic progression.
16. In all cases, at least one of $A$ or $B$ is an arithmetic progression.
