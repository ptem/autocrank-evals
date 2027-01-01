+++
title = "Classification of nontrivial multiplicative norms on the rational numbers"
kind = "claim"
+++

## Statement

A multiplicative norm on $\mathbb{Q}$ is a function $|\cdot| : \mathbb{Q} \to [0, \infty)$ such that (i) $|x| = 0 \iff x = 0$, (ii) $|xy| = |x|\,|y|$ for all $x, y \in \mathbb{Q}$, and (iii) $|x + y| \le |x| + |y|$ for all $x, y \in \mathbb{Q}$.
It is nontrivial if there exists $x \in \mathbb{Q} \setminus \{0\}$ with $|x| \neq 1$.
Two multiplicative norms $|\cdot|_1$ and $|\cdot|_2$ on $\mathbb{Q}$ are equivalent if there exists a real constant $\lambda > 0$ such that $|x|_1 = |x|_2^\lambda$ for all $x \in \mathbb{Q}$.
For each prime $p$, define the $p$-adic norm $|0|_p := 0$ and $|p^e (u/v)|_p := p^{-e}$ for $e \in \mathbb{Z}$ and nonzero integers $u, v$ coprime to $p$; denote the usual Euclidean absolute value by $|\cdot|_\infty$.
Then every nontrivial multiplicative norm $|\cdot|$ on $\mathbb{Q}$ is equivalent to exactly one member of the family $\{|\cdot|_\infty\} \cup \{|\cdot|_p : p \text{ prime}\}$.

## Proof

1. Let $|\cdot|$ be any nontrivial multiplicative norm on $\mathbb{Q}$.
2. First evaluate $|\cdot|$ on $1$ and $-1$. Since $1 \neq 0$, $|1| > 0$, and multiplicativity gives $|1| = |1 \cdot 1| = |1|^2$; dividing by $|1|$ yields $|1| = 1$.
3. Next, $|-1|^2 = |(-1)^2| = |1| = 1$, and since $|-1| \ge 0$ we obtain $|-1| = 1$.
4. Consequently, for every $x \in \mathbb{Q}$, $|-x| = |-1|\,|x| = |x|$, and for every $x \in \mathbb{Q} \setminus \{0\}$, $|x^{-1}| = |x|^{-1}$ because $|x|\,|x^{-1}| = |1| = 1$.
5. Furthermore, for any positive integer $n \ge 1$, induction with the triangle inequality gives $|n| = |1 + \dots + 1| \le n |1| = n$.
6. We verify that $|\cdot|_\infty$ and each $|\cdot|_p$ are pairwise inequivalent multiplicative norms (the norm axioms for $|\cdot|_\infty$ are standard, and well-definedness, multiplicativity, and the triangle inequality for $|\cdot|_p$ are verified in steps 60-64 below).
7. For any prime $p$, $|p|_p = p^{-1} < 1$ whereas $|p|_\infty = p > 1$, so there is no $\lambda > 0$ with $p^{-1} = p^\lambda$; hence $|\cdot|_p$ is not equivalent to $|\cdot|_\infty$.
8. For distinct primes $p \neq q$, $|p|_p = p^{-1} < 1$ whereas $|p|_q = 1$, so $p^{-1} = 1^\lambda = 1$ has no solution $\lambda > 0$; hence $|\cdot|_p$ and $|\cdot|_q$ are inequivalent.
9. Note that equivalence of multiplicative norms is symmetric ($|x|_1 = |x|_2^\lambda \iff |x|_2 = |x|_1^{1/\lambda}$ with $1/\lambda > 0$) and transitive ($|x|_1 = |x|_2^{\lambda_1}$ and $|x|_2 = |x|_3^{\lambda_2}$ give $|x|_1 = |x|_3^{\lambda_1 \lambda_2}$ with $\lambda_1 \lambda_2 > 0$). Thus any nontrivial multiplicative norm $|\cdot|$ can be equivalent to at most one member of $\{|\cdot|_\infty\} \cup \{|\cdot|_p : p \text{ prime}\}$.
10. To prove existence, split into two mutually exclusive cases depending on whether $|\cdot|$ is unbounded above by $1$ on the positive integers.
11. Case 1: There exists an integer $n_0 \ge 2$ such that $|n_0| > 1$.
12. Fix arbitrary integers $a \ge 2$ and $b \ge 2$, and let $k \ge 1$ be any positive integer.
13. Express $a^k$ in base $b$: there exists a unique nonnegative integer $r = r(k) := \lfloor k \log_b a \rfloor$ and unique digits $d_0, d_1, \dots, d_r \in \{0, 1, \dots, b - 1\}$ with $d_r \neq 0$ such that $a^k = \sum_{j=0}^r d_j b^j$.
14. Notice that $b^r \le a^k < b^{r+1}$, so $0 \le r \le k \log_b a$, and the number of terms in the sum is $r + 1 \le k \log_b a + 1$.
15. Applying the triangle inequality and multiplicativity to the base-$b$ expansion gives $|a|^k = |a^k| \le \sum_{j=0}^r |d_j|\,|b|^j$.
16. For every $0 \le j \le r$, since $0 \le d_j \le b - 1$, we have $|d_j| \le d_j \le b$ (by axiom (i) when $d_j = 0$, and by step 5 when $d_j \ge 1$).
17. Moreover, letting $M_b := \max(1, |b|) \ge 1$, we have $|b|^j \le M_b^j \le M_b^r \le M_b^{k \log_b a}$ for every $0 \le j \le r$.
18. Substituting steps 16 and 17 into step 15 yields $|a|^k \le (r + 1) \cdot b \cdot M_b^{k \log_b a} \le (k \log_b a + 1) \cdot b \cdot M_b^{k \log_b a}$.
19. Taking positive $k$-th roots of both sides gives $|a| \le (k \log_b a + 1)^{1/k} \cdot b^{1/k} \cdot M_b^{\log_b a}$.
20. Since $\lim_{k \to \infty} b^{1/k} = 1$ and $\lim_{k \to \infty} (k \log_b a + 1)^{1/k} = 1$, letting $k \to \infty$ yields $|a| \le M_b^{\log_b a} = \max(1, |b|)^{\log_b a}$.
21. Now set $a := n_0$ in step 20, keeping $b \ge 2$ arbitrary.
22. Because $|n_0| > 1$ and $\log_b n_0 > 0$, we cannot have $M_b = 1$ (which would give $|n_0| \le 1^{\log_b n_0} = 1$); therefore $|b| > 1$ for every integer $b \ge 2$.
23. Hence $M_b = |b|$ for every integer $b \ge 2$, and step 20 simplifies to $|a| \le |b|^{\log_b a} = |b|^{\log a / \log b}$ for all integers $a, b \ge 2$.
24. Taking natural logarithms of both sides (which is valid because $|a| > 1$ and $|b| > 1$) and dividing by $\log a > 0$ gives $\frac{\log |a|}{\log a} \le \frac{\log |b|}{\log b}$ for all integers $a, b \ge 2$.
25. Reversing the roles of $a$ and $b$ gives the opposite inequality $\frac{\log |b|}{\log b} \le \frac{\log |a|}{\log a}$.
26. Therefore there exists a constant $\alpha \in \mathbb{R}$ independent of $a \ge 2$ such that $\frac{\log |a|}{\log a} = \alpha$, equivalently $|a| = a^\alpha$ for all integers $a \ge 2$.
27. Checking $a = 2$: since $|2| > 1$, we have $\alpha = \frac{\log |2|}{\log 2} > 0$; also step 5 gives $2^\alpha = |2| \le 2$, so $\alpha \le 1$. Thus $0 < \alpha \le 1$.
28. For $a = 1$, $|1| = 1 = 1^\alpha$, and for $a = 0$, $|0| = 0 = 0^\alpha$ since $\alpha > 0$.
29. By step 4, for any negative integer $-a$ ($a \ge 1$) we have $|-a| = |a| = a^\alpha = |-a|_\infty^\alpha$.
30. For any rational number $x = m/n \in \mathbb{Q}$ with $m \in \mathbb{Z}$ and $n \in \mathbb{Z}_{\ge 1}$, multiplicativity gives $|x| = |m| / |n| = |m|_\infty^\alpha / |n|_\infty^\alpha = |x|_\infty^\alpha$.
31. Since $\alpha > 0$, $|\cdot|$ is equivalent to $|\cdot|_\infty$ in Case 1.
32. Case 2: $|n| \le 1$ for every integer $n \ge 1$.
33. By step 4, we also have $|-n| = |n| \le 1$ for all $n \ge 1$, and $|0| = 0 \le 1$, so $|m| \le 1$ for every integer $m \in \mathbb{Z}$.
34. We claim there exists an integer $n \ge 2$ with $|n| < 1$.
35. Indeed, suppose to the contrary that $|n| = 1$ for all $n \ge 1$; then by step 4 every nonzero $x = m/n \in \mathbb{Q}^\times$ would satisfy $|x| = |m|/|n| = 1$, contradicting nontriviality of $|\cdot|$.
36. Let $p$ be the least integer $\ge 2$ satisfying $|p| < 1$.
37. We show that $p$ is prime. If $p = rs$ with integers $1 < r, s < p$, then by minimality of $p$ we have $|r| = 1$ and $|s| = 1$, giving $|p| = |r|\,|s| = 1$, contradicting $|p| < 1$.
38. Thus $p$ is a prime number with $0 < |p| < 1$.
39. Next we prove that $|a| = 1$ for every integer $a \in \mathbb{Z}$ not divisible by $p$.
40. Assume for contradiction that there exists $a \in \mathbb{Z}$ with $p \nmid a$ and $|a| \neq 1$.
41. By step 33, $|a| \le 1$, so $|a| < 1$ (and $a \neq 0$ because $p \nmid a$).
42. Since both $0 < |a| < 1$ and $0 < |p| < 1$, there exists a positive integer $k \ge 1$ large enough that $|a|^k < 1/2$ and $|p|^k < 1/2$.
43. Because $p$ is prime and $p \nmid a$, the nonzero integers $a^k$ and $p^k$ are coprime: $\gcd(a^k, p^k) = 1$.
44. By the Euclidean algorithm in $\mathbb{Z}$, there exist integers $u, v \in \mathbb{Z}$ such that $u a^k + v p^k = 1$.
45. Applying the triangle inequality and multiplicativity to $1 = u a^k + v p^k$ yields $1 = |1| = |u a^k + v p^k| \le |u|\,|a|^k + |v|\,|p|^k$.
46. Crucially, step 33 guarantees $|u| \le 1$ and $|v| \le 1$ regardless of the size of $u$ and $v$.
47. Combining steps 42, 45, and 46 gives $1 \le 1 \cdot |a|^k + 1 \cdot |p|^k < \frac{1}{2} + \frac{1}{2} = 1$, a contradiction.
48. Therefore $|a| = 1$ for every integer $a$ with $p \nmid a$.
49. Define the real constant $\lambda := \frac{-\log |p|}{\log p}$.
50. Since $0 < |p| < 1$ and $p \ge 2$, we have $-\log |p| > 0$ and $\log p > 0$, so $\lambda > 0$, and $p^{-\lambda} = e^{-\lambda \log p} = e^{\log |p|} = |p|$.
51. Now let $x \in \mathbb{Q}^\times$ be any nonzero rational number.
52. By unique prime factorization in $\mathbb{Z}$, write $x = p^e (u / v)$ where $e \in \mathbb{Z}$ and $u, v \in \mathbb{Z} \setminus \{0\}$ satisfy $p \nmid u$ and $p \nmid v$.
53. By step 48, $|u| = 1$ and $|v| = 1$.
54. By multiplicativity and step 4, $|x| = |p|^e \cdot |u| / |v| = |p|^e = (p^{-\lambda})^e = (p^{-e})^\lambda = |x|_p^\lambda$.
55. For $x = 0$, we also have $|0| = 0 = 0^\lambda = |0|_p^\lambda$ because $\lambda > 0$.
56. Thus $|x| = |x|_p^\lambda$ holds for every $x \in \mathbb{Q}$, proving that $|\cdot|$ is equivalent to $|\cdot|_p$ in Case 2.
57. Note that in Case 2, once equivalence with $|\cdot|_p$ is established, the stronger ultrametric inequality $|x + y| \le \max(|x|, |y|)$ follows a posteriori for all $x, y \in \mathbb{Q}$: indeed, $v_p(x + y) \ge \min(v_p(x), v_p(y))$ implies $|x + y|_p \le \max(|x|_p, |y|_p)$, and raising both sides to $\lambda > 0$ preserves monotonicity.
58. Conversely, the proof of steps 39-48 never invoked the ultrametric inequality before establishing $|x| = |x|_p^\lambda$, relying solely on the ordinary triangle inequality and $|u|, |v| \le 1$.
59. Let us also verify directly that the prime $p$ in step 36 is unique directly from step 48: for any prime $q \neq p$, $p \nmid q$ implies $|q| = 1$, so $p$ is the sole prime with $|p| < 1$.
60. To verify that every $x \in \mathbb{Q}^\times$ admits a unique exponent $e = v_p(x)$ in step 52, observe that if $p^{e_1} u_1 / v_1 = p^{e_2} u_2 / v_2$ with $e_1 > e_2$ and $p \nmid u_1 v_1 u_2 v_2$, then $p^{e_1 - e_2} u_1 v_2 = u_2 v_1$ implies $p \mid u_2 v_1$, contradicting primality of $p$.
61. Hence $|x|_p$ in the statement is well defined and independent of the choice of coprime integers $u, v$.
62. Multiplicativity of $|\cdot|_p$ follows immediately: if $x = 0$ or $y = 0$ then $|xy|_p = 0 = |x|_p |y|_p$, while for $x = p^{e_1} u_1 / v_1$ and $y = p^{e_2} u_2 / v_2$ in $\mathbb{Q}^\times$ ($p \nmid u_1 v_1 u_2 v_2$), primality of $p$ gives $p \nmid (u_1 u_2)(v_1 v_2)$ so $v_p(xy) = e_1 + e_2 = v_p(x) + v_p(y)$ and $|xy|_p = p^{-(e_1 + e_2)} = |x|_p |y|_p$.
63. For the triangle inequality on $|\cdot|_p$, observe that $|x + y|_p \le \max(|x|_p, |y|_p)$ holds trivially if $x = 0$, $y = 0$, or $x + y = 0$. Otherwise $x, y, x + y \in \mathbb{Q}^\times$; write $x = p^{e_1} u_1 / v_1$ and $y = p^{e_2} u_2 / v_2$ with $p \nmid u_1 v_1 u_2 v_2$, and assume without loss of generality that $e_1 \le e_2$. Then $x + y = p^{e_1} w / (v_1 v_2)$ where $w := u_1 v_2 + p^{e_2 - e_1} u_2 v_1 \in \mathbb{Z} \setminus \{0\}$ has $v_p(w) \ge 0$ and $p \nmid v_1 v_2$, so $v_p(x + y) = e_1 + v_p(w) \ge e_1 = \min(v_p(x), v_p(y))$.
64. Thus $|x + y|_p \le \max(|x|_p, |y|_p) \le |x|_p + |y|_p$, confirming that $|\cdot|_p$ satisfies (i)-(iii) (and hence $|\cdot|_p^\lambda$ satisfies the triangle inequality for every $\lambda > 0$, even when $\lambda > 1$, because $\max(A, B)^\lambda = \max(A^\lambda, B^\lambda) \le A^\lambda + B^\lambda$).
65. By contrast, in Case 1 the restriction $\alpha \le 1$ obtained in step 27 is sharp, since $|1 + 1|_\infty^\alpha = 2^\alpha \le 1^\alpha + 1^\alpha = 2$ holds if and only if $\alpha \le 1$.
66. Combining existence from Case 1 (steps 11-31) and Case 2 (steps 32-56) with pairwise inequivalence from steps 6-9 completes the proof.
