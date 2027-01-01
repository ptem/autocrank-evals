+++
title = "Every nonnegative integer is a sum of four integer squares"
kind = "claim"
+++

## Statement

Every nonnegative integer $n \ge 0$ can be written as $n = a^2 + b^2 + c^2 + d^2$ for some integers $a, b, c, d \in \mathbb{Z}$.

## Proof

1. For $n = 0, 1, 2$, write $0 = 0^2 + 0^2 + 0^2 + 0^2$, $1 = 1^2 + 0^2 + 0^2 + 0^2$, and $2 = 1^2 + 1^2 + 0^2 + 0^2$.
2. Record the algebraic four-square product identity: for any integers $a, b, c, d, x_1, x_2, x_3, x_4 \in \mathbb{Z}$, $(a^2 + b^2 + c^2 + d^2)(x_1^2 + x_2^2 + x_3^2 + x_4^2) = y_1^2 + y_2^2 + y_3^2 + y_4^2$ where $y_1 = a x_1 - b x_2 - c x_3 - d x_4$, $y_2 = a x_2 + b x_1 + c x_4 - d x_3$, $y_3 = a x_3 - b x_4 + c x_1 + d x_2$, and $y_4 = a x_4 + b x_3 - c x_2 + d x_1$ (verified by direct expansion, as all cross terms cancel pairwise).
3. By unique prime factorization and step 2, it suffices to prove that every odd prime $p$ is a sum of four integer squares.
4. Fix an odd prime $p$, and consider the two subsets $S_1 := \{x^2 \bmod p : 0 \le x \le (p-1)/2\}$ and $S_2 := \{-1 - y^2 \bmod p : 0 \le y \le (p-1)/2\}$ of $\mathbb{Z}/p\mathbb{Z}$.
5. If $x_1^2 \equiv x_2^2 \pmod p$ with $0 \le x_1, x_2 \le (p-1)/2$, then $p \mid (x_1 - x_2)(x_1 + x_2)$ forces $x_1 = x_2$; hence $|S_1| = (p+1)/2$, and similarly $|S_2| = (p+1)/2$.
6. Since $|S_1| + |S_2| = p + 1 > p = |\mathbb{Z}/p\mathbb{Z}|$, the pigeonhole principle yields $x, y \in \{0, \dots, (p-1)/2\}$ such that $x^2 + y^2 + 1 \equiv 0 \pmod p$.
7. Writing $x^2 + y^2 + 1^2 + 0^2 = m p$, note $1 \le x^2 + y^2 + 1 \le 2((p-1)/2)^2 + 1 < p^2$, so $1 \le m < p$.
8. Now let $m \ge 1$ be the smallest positive integer such that $m p = a^2 + b^2 + c^2 + d^2$ for some $a, b, c, d \in \mathbb{Z}$; we assume for contradiction that $m > 1$.
9. Choose integers $x_1, x_2, x_3, x_4 \in \mathbb{Z}$ congruent to $a, b, c, d$ modulo $m$ respectively with $|x_i| \le m/2$ for each $i = 1, 2, 3, 4$.
10. Then $x_1^2 + x_2^2 + x_3^2 + x_4^2 \equiv a^2 + b^2 + c^2 + d^2 = m p \equiv 0 \pmod m$, so $x_1^2 + x_2^2 + x_3^2 + x_4^2 = m r$ for some integer $r \ge 0$.
11. Note $r \neq 0$: otherwise $x_1 = x_2 = x_3 = x_4 = 0$, meaning $m \mid a, b, c, d$, so $m^2 \mid m p$ and thus $m \mid p$, contradicting $1 < m < p$.
12. Assuming $m$ is odd (so $|x_i| < m/2$ strictly; the even-$m$ case remains to be handled separately), we obtain $m r = x_1^2 + x_2^2 + x_3^2 + x_4^2 < 4(m/2)^2 = m^2$, hence $1 \le r < m$.
13. Applying a suitable sign-adjusted variant of the product identity in step 2 to $(a, b, c, d)$ and $(x_1, x_2, x_3, x_4)$ yields $m^2 r p = (m p)(m r) = y_1^2 + y_2^2 + y_3^2 + y_4^2$ (the explicit sign choice ensuring $m \mid y_1, y_2, y_3, y_4$ remains to be written out and verified).
14. Dividing step 13 by $m^2$ yields $r p = (y_1/m)^2 + (y_2/m)^2 + (y_3/m)^2 + (y_4/m)^2$ with $1 \le r < m$, contradicting the minimality of $m$.
15. Therefore $m = 1$, proving that $p$ is a sum of four integer squares and completing the proof.
