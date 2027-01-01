+++
title = "Nonexistence of nonzero integer solutions to the symmetric cubic equation"
kind = "claim"
+++

## Statement

There do not exist nonzero integers $x, y, z \in \mathbb{Z} \setminus \{0\}$ satisfying $x^3 + y^3 + z^3 = 0$.

## Proof

1. Suppose for contradiction that the set $\mathcal{S} := \{(x, y, z) \in (\mathbb{Z} \setminus \{0\})^3 : x^3 + y^3 + z^3 = 0\}$ is nonempty.
2. Dividing any triple $(x, y, z) \in \mathcal{S}$ by $d := \gcd(|x|, |y|, |z|) \ge 1$ preserves the equation and keeps all three entries nonzero, so $\mathcal{S}$ contains a primitive triple with $\gcd(|x|, |y|, |z|) = 1$.
3. If a prime $\ell$ divides two entries of a primitive triple $(x, y, z) \in \mathcal{S}$, say $\ell \mid x$ and $\ell \mid y$, then $\ell^3 \mid (-x^3 - y^3) = z^3$, so $\ell \mid z$, contradicting $\gcd(|x|, |y|, |z|) = 1$; hence every primitive triple is pairwise coprime.
4. Reducing $x^3 + y^3 + z^3 = 0$ modulo $2$ gives $x + y + z \equiv 0 \pmod{2}$, so the number of even entries in a primitive triple is either $1$ or $3$.
5. Pairwise coprimality excludes all three entries being even, so every primitive triple has exactly one even entry and two odd entries.
6. By symmetry of the equation, we may permute each primitive triple so that its third entry $z$ is even and $x, y$ are both odd.
7. Choose a primitive triple $(x, y, z) \in \mathcal{S}$ with $2 \mid z$ and $2 \nmid xy$ minimizing the positive integer $|z|$.
8. Since $x$ and $y$ are odd integers, both $x + y$ and $x - y$ are even, so $p := (x + y)/2$ and $q := (x - y)/2$ are integers with $x = p + q$ and $y = p - q$.
9. Note that $p \neq 0$, because $p = 0$ would imply $x + y = 0$ and hence $z^3 = -(x^3 + y^3) = 0$, contradicting $z \neq 0$.
10. Also $q \neq 0$, because $q = 0$ would imply $x = y$ and hence $z^3 = -2x^3$, forcing $2 \mid z^3$, so $2 \mid z$ and $8 \mid z^3 = -2x^3$, giving $4 \mid x^3$, contradicting that $x$ is odd.
11. Any common prime divisor of $p$ and $q$ divides both $p + q = x$ and $p - q = y$, contradicting $\gcd(|x|, |y|) = 1$; therefore $\gcd(|p|, |q|) = 1$.
12. Because $p + q = x$ is odd, the integers $p$ and $q$ have opposite parity, meaning $p \not\equiv q \pmod{2}$.
13. Expanding $x^3 + y^3 = (p + q)^3 + (p - q)^3$ yields $2p(p^2 + 3q^2) = (-z)^3$.
14. Since $p$ and $q$ have opposite parity, $p^2 + 3q^2 \equiv p^2 + q^2 \equiv 1 \pmod{2}$, so $p^2 + 3q^2$ is odd and $\gcd(2, p^2 + 3q^2) = 1$.
15. Let $g := \gcd(|2p|, p^2 + 3q^2) = \gcd(|p|, p^2 + 3q^2)$. Any prime $\ell \mid g$ divides $p$ and hence divides $(p^2 + 3q^2) - p^2 = 3q^2$.
16. Since $\gcd(|p|, |q|) = 1$, no prime dividing $p$ divides $q$, so $\ell \mid 3$; moreover $9 \nmid (p^2 + 3q^2)$ whenever $3 \mid p$ because $3 \nmid q$ implies $p^2 + 3q^2 \equiv 3q^2 \not\equiv 0 \pmod{9}$. Thus $g \in \{1, 3\}$, with $g = 1$ if $3 \nmid p$ and $g = 3$ if $3 \mid p$.
17. We next establish a parametrization lemma: if $a, b \in \mathbb{Z} \setminus \{0\}$ satisfy $\gcd(|a|, |b|) = 1$, $a \not\equiv b \pmod{2}$, $3 \nmid a$, and $a^2 + 3b^2 = s^3$ for an integer $s$, then there exist integers $u, v$ such that $a = u(u^2 - 9v^2)$ and $b = 3v(u^2 - v^2)$, with $\gcd(|u|, |v|) = 1$, $u \not\equiv v \pmod{2}$, and $3 \nmid u$.
18. To prove this lemma, observe first that $a^2 + 3b^2 \equiv 1 \pmod{2}$ and $a^2 + 3b^2 \equiv a^2 \not\equiv 0 \pmod{3}$, so $s$ is odd, $3 \nmid s$, and $s^3 = a^2 + 3b^2 \ge 1 + 3 = 4$, giving $s \ge 2$.
19. Let $\omega := (-1 + \sqrt{-3})/2 \in \mathbb{C}$, so $\omega^2 + \omega + 1 = 0$ and $\sqrt{-3} = 1 + 2\omega$, and consider the ring $\mathcal{O} := \mathbb{Z}[\omega] = \{c + d\omega : c, d \in \mathbb{Z}\}$ with multiplicative norm $N(c + d\omega) := |c + d\omega|^2 = c^2 - cd + d^2 \in \mathbb{Z}_{\ge 0}$.
20. Equivalently, every element of $\mathcal{O}$ has a unique representation $(m + n\sqrt{-3})/2$ with $m, n \in \mathbb{Z}$ and $m \equiv n \pmod{2}$ (via $c + d\omega = ((2c - d) + d\sqrt{-3})/2$), with norm $(m^2 + 3n^2)/4$, and $\mathbb{Z}[\sqrt{-3}] \subset \mathcal{O}$ is the subring where $m, n$ are both even.
21. For any $\beta, \gamma \in \mathcal{O}$ with $\gamma \neq 0$, write $\beta/\gamma = x_0 + y_0 \omega \in \mathbb{Q}(\omega)$ and choose integers $c_0, d_0$ with $|x_0 - c_0| \le 1/2$ and $|y_0 - d_0| \le 1/2$; setting $\kappa := c_0 + d_0 \omega \in \mathcal{O}$ and $\rho := \beta - \kappa \gamma \in \mathcal{O}$, we have $N(\rho/\gamma) = (x_0 - c_0)^2 - (x_0 - c_0)(y_0 - d_0) + (y_0 - d_0)^2 \le \frac{1}{4} + \frac{1}{4} + \frac{1}{4} = \frac{3}{4} < 1$, so $N(\rho) < N(\gamma)$.
22. Hence $\mathcal{O}$ is a Euclidean domain and therefore a unique factorization domain. Its unit group $\mathcal{O}^\times = \{\epsilon \in \mathcal{O} : N(\epsilon) = 1\}$ consists of the solutions to $(m^2 + 3n^2)/4 = 1$, namely $(m, n) \in \{(\pm 2, 0), (\pm 1, \pm 1)\}$, so $\mathcal{O}^\times = \{\pm 1, \pm \omega, \pm \omega^2\}$.
23. In $\mathcal{O}$, the equation $a^2 + 3b^2 = s^3$ factors as $\alpha_+ \alpha_- = s^3$ with $\alpha_{\pm} := a \pm b\sqrt{-3} \in \mathbb{Z}[\sqrt{-3}] \subset \mathcal{O}$.
24. Let $\delta \in \mathcal{O}$ be any common divisor of $\alpha_+$ and $\alpha_-$ in $\mathcal{O}$. Then $\delta$ divides $\alpha_+ + \alpha_- = 2a$ and $\alpha_+ - \alpha_- = 2b\sqrt{-3}$, so $N(\delta)$ divides both $N(2a) = 4a^2$ and $N(2b\sqrt{-3}) = 12b^2$.
25. Since $\gcd(a^2, b^2) = 1$ and $3 \nmid a$, we have $N(\delta) \mid \gcd(4a^2, 12b^2) = 4$. On the other hand, $\delta \mid \alpha_+$ implies $N(\delta) \mid N(\alpha_+) = s^3$, which is odd, forcing $N(\delta) = 1$ and $\delta \in \mathcal{O}^\times$.
26. Thus $\alpha_+$ and $\alpha_-$ are coprime in the UFD $\mathcal{O}$, so each irreducible factor of $s^3$ dividing $\alpha_+$ appears in $\alpha_+$ with multiplicity divisible by $3$; hence there exist $\epsilon_0 \in \mathcal{O}^\times$ and $\gamma \in \mathcal{O}$ such that $\alpha_+ = \epsilon_0 \gamma^3$.
27. Write $\gamma = (m + n\sqrt{-3})/2$ with $m \equiv n \pmod{2}$. Since $N(\gamma)^3 = N(\alpha_+) = s^3$ is odd, $N(\gamma) = (m^2 + 3n^2)/4$ is odd.
28. We claim there exists $j \in \{0, 1, 2\}$ such that $\alpha := \omega^j \gamma$ lies in $\mathbb{Z}[\sqrt{-3}]$. If $m$ and $n$ are both even, $j = 0$ works immediately.
29. If $m$ and $n$ are both odd, then either $m \equiv n \pmod{4}$ or $m \equiv -n \pmod{4}$. In the first case $\omega \gamma = ((-m - 3n)/4) + ((m - n)/4)\sqrt{-3} \in \mathbb{Z}[\sqrt{-3}]$ because $-m - 3n \equiv -4n \equiv 0 \pmod{4}$ and $m - n \equiv 0 \pmod{4}$; in the second case $\omega^2 \gamma = ((-m + 3n)/4) + ((-m - n)/4)\sqrt{-3} \in \mathbb{Z}[\sqrt{-3}]$ because $-m + 3n \equiv 4n \equiv 0 \pmod{4}$ and $-m - n \equiv 0 \pmod{4}$.
30. Because $(\omega^j)^3 = 1$, we have $\alpha^3 = \gamma^3$ and therefore $a + b\sqrt{-3} = \epsilon_0 \alpha^3$ with $\alpha = u_0 + v_0 \sqrt{-3} \in \mathbb{Z}[\sqrt{-3}]$.
31. Absorbing a possible sign from $\epsilon_0$ into $\alpha$ (since $(-1)^3 = -1$), we obtain $a + b\sqrt{-3} = \epsilon (u + v\sqrt{-3})^3$ with $u, v \in \mathbb{Z}$ and $\epsilon \in \{1, \omega, \omega^2\}$.
32. Setting $A := u(u^2 - 9v^2)$ and $B := 3v(u^2 - v^2)$, we have $(u + v\sqrt{-3})^3 = A + B\sqrt{-3}$. Taking norms gives $(u^2 + 3v^2)^3 = s^3$, so $u^2 + 3v^2 = s$ is odd, forcing $u \not\equiv v \pmod{2}$, whence $A \equiv u \pmod{2}$ and $B \equiv v \pmod{2}$ also have opposite parity.
33. Consequently $A - B$ is odd. If $\epsilon = \omega$, then $\omega(A + B\sqrt{-3}) = ((-A - 3B) + (A - B)\sqrt{-3})/2 \notin \mathbb{Z}[\sqrt{-3}]$ because $A - B$ is odd; similarly $\omega^2(A + B\sqrt{-3}) = ((-A + 3B) + (-A - B)\sqrt{-3})/2 \notin \mathbb{Z}[\sqrt{-3}]$ because $-A - B$ is odd.
34. Since $a + b\sqrt{-3} \in \mathbb{Z}[\sqrt{-3}]$, we must have $\epsilon = 1$, giving $a = u(u^2 - 9v^2)$ and $b = 3v(u^2 - v^2)$.
35. Any common prime divisor of $u$ and $v$ divides both $a = u(u^2 - 9v^2)$ and $b = 3v(u^2 - v^2)$, contradicting $\gcd(|a|, |b|) = 1$; thus $\gcd(|u|, |v|) = 1$, $u \not\equiv v \pmod{2}$ by step 32, and $3 \nmid u$ since $3 \nmid a$, completing the proof of the parametrization lemma.
36. We now return to $2p(p^2 + 3q^2) = (-z)^3$ and split into two cases according to whether $3 \nmid p$ or $3 \mid p$.
37. Case 1: $3 \nmid p$. By step 16, $\gcd(|2p|, p^2 + 3q^2) = 1$, and their product is the cube $(-z)^3$.
38. By unique factorization in $\mathbb{Z}$, there exist nonzero integers $r, s$ with $2p = r^3$, $p^2 + 3q^2 = s^3$, $\gcd(|r|, |s|) = 1$, and $rs = -z$.
39. Since $p, q \neq 0$, we have $s^3 = p^2 + 3q^2 \ge 4$, so $s \ge 2$ and hence $|r| < |r| s = |z|$.
40. Also $r^3 = 2p$ is even, so $2 \mid r$.
41. Apply the parametrization lemma of steps 17-35 with $(a, b) = (p, q)$: all hypotheses hold because $p, q \neq 0$, $\gcd(|p|, |q|) = 1$, $p \not\equiv q \pmod{2}$, $3 \nmid p$, and $p^2 + 3q^2 = s^3$.
42. This yields integers $u, v$ with $p = u(u^2 - 9v^2)$, $q = 3v(u^2 - v^2)$, $\gcd(|u|, |v|) = 1$, $u \not\equiv v \pmod{2}$, and $3 \nmid u$.
43. Since $p \neq 0$, we have $u \neq 0$, $u - 3v \neq 0$, and $u + 3v \neq 0$; moreover $q \neq 0$ implies $v \neq 0$.
44. Substituting $p = u(u - 3v)(u + 3v)$ into $2p = r^3$ gives $(2u)(u - 3v)(u + 3v) = r^3$.
45. Because $u$ and $v$ have opposite parity, both $u - 3v$ and $u + 3v$ are odd, so $\gcd(2, u - 3v) = \gcd(2, u + 3v) = 1$.
46. Any prime $\ell$ dividing both $u$ and $u \pm 3v$ divides $3v$; since $\gcd(|u|, |v|) = 1$ and $3 \nmid u$, no such prime exists, so $\gcd(|2u|, |u - 3v|) = \gcd(|2u|, |u + 3v|) = 1$.
47. Any prime $\ell$ dividing both $u - 3v$ and $u + 3v$ divides their sum $2u$ and difference $6v$; since $u \pm 3v$ are odd, $\ell \neq 2$, so $\ell \mid u$ and $\ell \mid 3v$, again impossible by $3 \nmid u$ and $\gcd(|u|, |v|) = 1$.
48. Thus $2u$, $u - 3v$, and $u + 3v$ are pairwise coprime nonzero integers whose product is the cube $r^3$.
49. By unique factorization in $\mathbb{Z}$, there exist nonzero pairwise coprime integers $a_1, b_1, c_1$ with $u - 3v = a_1^3$, $u + 3v = b_1^3$, and $2u = c_1^3$.
50. Notice that $a_1^3 + b_1^3 + (-c_1)^3 = (u - 3v) + (u + 3v) - 2u = 0$, so $(a_1, b_1, -c_1) \in \mathcal{S}$ is a primitive triple.
51. Because $c_1^3 = 2u$ is even while $a_1^3, b_1^3$ are odd, $-c_1$ is the unique even entry of $(a_1, b_1, -c_1)$.
52. Moreover, since $u^2 - 9v^2$ is a nonzero integer, $|u^2 - 9v^2| \ge 1$, so $|c_1|^3 = |2u| \le |2u(u^2 - 9v^2)| = |2p| = |r|^3$.
53. Combining $|c_1| \le |r|$ with step 39 ($|r| < |z|$) gives $|-c_1| = |c_1| < |z|$, contradicting the minimality of $|z|$ in step 7.
54. Case 2: $3 \mid p$. Write $p = 3p_1$ for a nonzero integer $p_1$.
55. Since $\gcd(|p|, |q|) = 1$, we have $3 \nmid q$ and $\gcd(|p_1|, |q|) = 1$.
56. Because $p = 3p_1 \equiv p_1 \pmod{2}$ and $p \not\equiv q \pmod{2}$, the integers $p_1$ and $q$ also have opposite parity.
57. Substituting $p = 3p_1$ into step 13 yields $(-z)^3 = 6p_1(9p_1^2 + 3q^2) = 18 p_1 (q^2 + 3p_1^2)$.
58. Since $q$ and $p_1$ have opposite parity, $q^2 + 3p_1^2$ is odd, so $\gcd(2, q^2 + 3p_1^2) = 1$.
59. Because $3 \nmid q$, we have $q^2 + 3p_1^2 \equiv q^2 \not\equiv 0 \pmod{3}$, so $\gcd(3, q^2 + 3p_1^2) = 1$.
60. Any prime $\ell$ dividing both $p_1$ and $q^2 + 3p_1^2$ divides $q^2$, hence divides $q$, contradicting $\gcd(|p_1|, |q|) = 1$; therefore $\gcd(|18 p_1|, q^2 + 3p_1^2) = 1$.
61. By unique factorization in $\mathbb{Z}$, there exist nonzero integers $r, s$ with $18 p_1 = r^3$, $q^2 + 3p_1^2 = s^3$, $\gcd(|r|, |s|) = 1$, and $rs = -z$.
62. Since $q, p_1 \neq 0$, we have $s^3 = q^2 + 3p_1^2 \ge 4$, so $s \ge 2$ and $|r| < |z|$.
63. From $r^3 = 18 p_1 = 2 \cdot 3^2 p_1$, both $2$ and $3$ divide $r^3$, hence $6 \mid r$. Write $r = 3r_1$ with $r_1 \in \mathbb{Z} \setminus \{0\}$ even, so $27 r_1^3 = 18 p_1$, which simplifies to $3 r_1^3 = 2 p_1$, hence $3 \mid p_1$ and $r_1^3 = 2(p_1/3)$.
64. Apply the parametrization lemma of steps 17-35 with $(a, b) = (q, p_1)$: all hypotheses hold since $q, p_1 \neq 0$, $\gcd(|q|, |p_1|) = 1$, $q \not\equiv p_1 \pmod{2}$, $3 \nmid q$, and $q^2 + 3p_1^2 = s^3$.
65. This gives integers $u, v$ with $q = u(u^2 - 9v^2)$, $p_1 = 3v(u^2 - v^2)$, $\gcd(|u|, |v|) = 1$, $u \not\equiv v \pmod{2}$, and $3 \nmid u$.
66. Since $p_1 \neq 0$, we have $v \neq 0$, $u - v \neq 0$, and $u + v \neq 0$.
67. Substituting $p_1/3 = v(u - v)(u + v)$ into $r_1^3 = 2(p_1/3)$ from step 63 yields $(2v)(u - v)(u + v) = r_1^3$.
68. Because $u$ and $v$ have opposite parity, $u - v$ and $u + v$ are both odd, so $\gcd(2, u - v) = \gcd(2, u + v) = 1$.
69. Any prime $\ell$ dividing $v$ and $u \pm v$ divides $u$, contradicting $\gcd(|u|, |v|) = 1$; thus $\gcd(|2v|, |u - v|) = \gcd(|2v|, |u + v|) = 1$.
70. Any prime $\ell$ dividing both $u - v$ and $u + v$ divides their sum $2u$ and difference $2v$; since $u \pm v$ are odd, $\ell \neq 2$, so $\ell \mid \gcd(|u|, |v|) = 1$, impossible.
71. Hence $2v$, $u - v$, and $u + v$ are pairwise coprime nonzero integers whose product is $r_1^3$.
72. By unique factorization in $\mathbb{Z}$, there exist nonzero pairwise coprime integers $a_1, b_1, c_1$ with $u - v = a_1^3$, $u + v = b_1^3$, and $2v = c_1^3$.
73. Then $b_1^3 + (-a_1)^3 + (-c_1)^3 = (u + v) - (u - v) - 2v = 0$, so $(b_1, -a_1, -c_1) \in \mathcal{S}$ is a primitive triple.
74. Because $c_1^3 = 2v$ is even while $a_1^3, b_1^3$ are odd, $-c_1$ is the unique even entry of $(b_1, -a_1, -c_1)$.
75. Since $u^2 - v^2$ is a nonzero integer, $|u^2 - v^2| \ge 1$, giving $|c_1|^3 = |2v| \le |2v(u^2 - v^2)| = |r_1|^3 = |r/3|^3 < |r|^3 < |z|^3$.
76. Hence $|-c_1| = |c_1| < |z|$, contradicting the minimality of $|z|$ in step 7 in Case 2 as well; therefore $\mathcal{S} = \emptyset$.
