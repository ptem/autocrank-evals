+++
title = "Quantitative decomposition error for pairwise nearly-orthogonal Hilbert subspaces"
kind = "claim"
+++

## Statement

Let $V$ be a finite-dimensional real inner-product space and let $X^0, X^1, \dots, X^n$ ($n \ge 1$) be nonzero subspaces spanning $V = X^0 + X^1 + \dots + X^n$. Suppose there exists $\delta \in (0, \frac{1}{4n})$ such that for all distinct indices $i \neq j$ in $\{0, \dots, n\}$ and all $a_i \in X^i$, $a_j \in X^j$, one has $|\langle a_i, a_j \rangle| \le \delta \|a_i\| \|a_j\|$. Let $\mathcal{Q}_{X^j} : V \to X^j$ denote the orthogonal projection onto $X^j$. Then for every vector $\psi \in V$,
$$\left\|\psi - \sum_{j=0}^n \mathcal{Q}_{X^j} \psi\right\| \le \frac{\sqrt{n(n+1)/2}\,\delta}{\sqrt{1 - n\delta}} \|\psi\|.$$

## Proof

1. First observe that the pairwise angle hypothesis $|\langle a_i, a_j \rangle| \le \delta \|a_i\| \|a_j\|$ ($i \neq j$) is equivalent to the operator-norm bound $\|\mathcal{Q}_{X^i} \mathcal{Q}_{X^j}\| \le \delta$ for all $i \neq j$.
2. Indeed, for any $v \in V$, setting $a_j := \mathcal{Q}_{X^j} v \in X^j$ and $a_i := \mathcal{Q}_{X^i} a_j \in X^i$ gives $\|a_i\|^2 = \langle a_i, a_j \rangle \le \delta \|a_i\| \|a_j\|$, so $\|\mathcal{Q}_{X^i} \mathcal{Q}_{X^j} v\| = \|a_i\| \le \delta \|a_j\| \le \delta \|v\|$.
3. Next we establish a two-sided frame estimate for any sum $a = \sum_{r=0}^m a_r$ with $0 \le m \le n$ and $a_r \in X^r$.
4. Expanding the squared norm gives $\|a\|^2 = \sum_{r=0}^m \|a_r\|^2 + \sum_{0 \le r \neq s \le m} \langle a_r, a_s \rangle$.
5. For every pair $r \neq s$, the angle hypothesis and the arithmetic-geometric mean inequality give $|\langle a_r, a_s \rangle| \le \delta \|a_r\| \|a_s\| \le \frac{\delta}{2}(\|a_r\|^2 + \|a_s\|^2)$.
6. Summing over all $m(m+1)$ ordered pairs $(r, s)$ with $r \neq s$ counts each index $r$ exactly $2m$ times (once as first index and once as second index), yielding $\left|\sum_{r \neq s} \langle a_r, a_s \rangle\right| \le m \delta \sum_{r=0}^m \|a_r\|^2$.
7. Substituting step 6 into step 4 yields the two-sided norm comparison $(1 - m\delta) \sum_{r=0}^m \|a_r\|^2 \le \left\|\sum_{r=0}^m a_r\right\|^2 \le (1 + m\delta) \sum_{r=0}^m \|a_r\|^2$.
8. Because $0 < \delta < \frac{1}{4n}$, we have $1 - m\delta \ge 1 - n\delta > \frac{3}{4} > 0$ for every $0 \le m \le n$.
9. In particular, if $\sum_{r=0}^m a_r = 0$ with $a_r \in X^r$, then step 7 forces $\sum_{r=0}^m \|a_r\|^2 = 0$, so $a_r = 0$ for every $r$; thus $V = X^0 \oplus_{\mathrm{alg}} X^1 \oplus_{\mathrm{alg}} \dots \oplus_{\mathrm{alg}} X^n$ is an algebraic direct sum.
10. For each $m \in \{0, 1, \dots, n\}$, define the partial flag subspace $M^m := X^0 + X^1 + \dots + X^m \subseteq V$, with the convention $M^{-1} := \{0\}$.
11. Note that $M^0 \subsetneq M^1 \subsetneq \dots \subsetneq M^n = V$ is a strictly increasing chain of subspaces because each $X^j$ is nonzero and $X^j \cap M^{j-1} = \{0\}$ by step 9.
12. Define the orthogonalized subspaces $Y^0 := M^0 = X^0$, and for each $1 \le j \le n$, set $Y^j := M^j \cap (M^{j-1})^\perp$.
13. Let us verify that $Y^0, Y^1, \dots, Y^n$ are pairwise orthogonal and span $V$.
14. If $0 \le j' < j \le n$, then $Y^{j'} \subseteq M^{j'} \subseteq M^{j-1}$ whereas $Y^j \subseteq (M^{j-1})^\perp$, so $Y^{j'} \perp Y^j$.
15. Furthermore, for every $0 \le m \le n$, induction on $m$ shows $M^m = Y^0 \oplus Y^1 \oplus \dots \oplus Y^m$: this is immediate for $m = 0$, and for $m \ge 1$ any $x \in M^m$ decomposes uniquely as $x = \mathcal{Q}_{M^{m-1}} x + (x - \mathcal{Q}_{M^{m-1}} x)$ with $\mathcal{Q}_{M^{m-1}} x \in M^{m-1}$ and $x - \mathcal{Q}_{M^{m-1}} x \in M^m \cap (M^{m-1})^\perp = Y^m$.
16. Setting $m = n$ yields the orthogonal direct-sum decomposition $V = Y^0 \oplus Y^1 \oplus \dots \oplus Y^n$.
17. Writing $\mathcal{Q}_{Y^j} : V \to Y^j$ for the orthogonal projection onto $Y^j$, every $\psi \in V$ satisfies $\psi = \sum_{j=0}^n \mathcal{Q}_{Y^j} \psi$ and $\|\psi\|^2 = \sum_{j=0}^n \|\mathcal{Q}_{Y^j} \psi\|^2$.
18. Next record the fundamental vanishing property of mixed projections for indices $j' < j$: for every $0 \le j' < j \le n$, we have $X^{j'} \subseteq M^{j'} \subseteq M^{j-1}$ and $Y^j \subseteq (M^{j-1})^\perp$.
19. Consequently $X^{j'} \perp Y^j$ whenever $j' < j$, which means the product of orthogonal projections satisfies $\mathcal{Q}_{X^{j'}} \mathcal{Q}_{Y^j} = 0$ for all $0 \le j' < j \le n$.
20. We now bound the distance between $Y^j$ and $X^j$, specifically establishing $\|(I - \mathcal{Q}_{X^j}) \mathcal{Q}_{Y^j}\| \le \frac{\sqrt{j}\,\delta}{\sqrt{1 - j\delta}}$ for every $0 \le j \le n$.
21. For $j = 0$, $Y^0 = X^0$, so $(I - \mathcal{Q}_{X^0}) \mathcal{Q}_{Y^0} = 0$, which satisfies the claimed bound $0 \le 0$.
22. Fix $j \in \{1, \dots, n\}$ and an arbitrary unit vector $b \in Y^j$ ($\|b\| = 1$).
23. Because $b \in Y^j \subseteq M^j = X^0 + \dots + X^j$, step 9 gives a unique expansion $b = \sum_{r=0}^j a_r$ with $a_r \in X^r$.
24. Split this sum as $b = a_j + q$, where $q := \sum_{r=0}^{j-1} a_r \in M^{j-1}$.
25. Because $b \in Y^j \subseteq (M^{j-1})^\perp$ and $q \in M^{j-1}$, we have $\langle b, q \rangle = 0$.
26. Taking the inner product of $b = a_j + q$ with $b$ gives $1 = \|b\|^2 = \langle b, a_j \rangle + \langle b, q \rangle = \langle b, a_j \rangle$.
27. Taking the inner product of $a_j = b - q$ with itself using $\langle b, q \rangle = 0$ yields the Pythagorean identity $\|a_j\|^2 = \|b\|^2 + \|q\|^2 = 1 + \|q\|^2$.
28. In particular $\|a_j\| \ge 1 > 0$. If $q = 0$, then $b = a_j \in X^j$, so $(I - \mathcal{Q}_{X^j}) b = 0$ and the bound holds trivially.
29. Assume now that $q \neq 0$, so $\|q\| > 0$. Taking the inner product of $a_j = b - q$ with $q$ and using $\langle b, q \rangle = 0$ gives $\langle a_j, q \rangle = -\|q\|^2$.
30. Expanding $q = \sum_{r=0}^{j-1} a_r$ and applying the pairwise angle hypothesis $|\langle a_j, a_r \rangle| \le \delta \|a_j\| \|a_r\|$ for each $0 \le r \le j - 1$ yields $\|q\|^2 = |\langle a_j, q \rangle| \le \sum_{r=0}^{j-1} |\langle a_j, a_r \rangle| \le \delta \|a_j\| \sum_{r=0}^{j-1} \|a_r\|$.
31. By the Cauchy–Schwarz inequality on $\mathbb{R}^j$, $\sum_{r=0}^{j-1} \|a_r\| \le \sqrt{j} \left(\sum_{r=0}^{j-1} \|a_r\|^2\right)^{1/2}$.
32. On the other hand, applying the lower frame bound of step 7 to $q = \sum_{r=0}^{j-1} a_r$ (with $m = j - 1$) gives $(1 - (j - 1)\delta) \sum_{r=0}^{j-1} \|a_r\|^2 \le \|q\|^2$.
33. Since $1 - (j - 1)\delta \ge 1 - j\delta > 0$, we obtain $\left(\sum_{r=0}^{j-1} \|a_r\|^2\right)^{1/2} \le \frac{\|q\|}{\sqrt{1 - j\delta}}$.
34. Substituting steps 31 and 33 into step 30 gives $\|q\|^2 \le \frac{\sqrt{j}\,\delta}{\sqrt{1 - j\delta}} \|a_j\| \|q\|$.
35. Dividing both sides by $\|q\| > 0$ yields the ratio estimate $\frac{\|q\|}{\|a_j\|} \le \frac{\sqrt{j}\,\delta}{\sqrt{1 - j\delta}}$.
36. Now compute $\|(I - \mathcal{Q}_{X^j}) b\|^2 = \|b\|^2 - \|\mathcal{Q}_{X^j} b\|^2 = 1 - \|\mathcal{Q}_{X^j} b\|^2$.
37. Because $a_j \in X^j$ is nonzero and $\mathcal{Q}_{X^j}$ is self-adjoint, step 26 gives $1 = \langle b, a_j \rangle = \langle b, \mathcal{Q}_{X^j} a_j \rangle = \langle \mathcal{Q}_{X^j} b, a_j \rangle \le \|\mathcal{Q}_{X^j} b\| \|a_j\|$.
38. Therefore $\|\mathcal{Q}_{X^j} b\| \ge \frac{1}{\|a_j\|}$, which implies $\|(I - \mathcal{Q}_{X^j}) b\|^2 \le 1 - \frac{1}{\|a_j\|^2} = \frac{\|a_j\|^2 - 1}{\|a_j\|^2}$.
39. Substituting $\|a_j\|^2 - 1 = \|q\|^2$ from step 27 and applying step 35 yields $\|(I - \mathcal{Q}_{X^j}) b\|^2 \le \frac{\|q\|^2}{\|a_j\|^2} \le \frac{j \delta^2}{1 - j\delta}$.
40. Taking square roots gives $\|(I - \mathcal{Q}_{X^j}) b\| \le \frac{\sqrt{j}\,\delta}{\sqrt{1 - j\delta}}$ for every unit vector $b \in Y^j$.
41. By homogeneity of the norm on $Y^j$, $\|(I - \mathcal{Q}_{X^j}) \mathcal{Q}_{Y^j} v\| \le \frac{\sqrt{j}\,\delta}{\sqrt{1 - j\delta}} \|\mathcal{Q}_{Y^j} v\| \le \frac{\sqrt{j}\,\delta}{\sqrt{1 - j\delta}} \|v\|$ for every $v \in V$ and every $0 \le j \le n$.
42. We also record an upper bound on the cross-projection norm $\|\mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}}\|$ for distinct indices, before assembling the full decomposition error.
43. For any $\psi \in V$, expand $\psi = \sum_{j'=0}^n \mathcal{Q}_{Y^{j'}} \psi$ (step 17) inside each projection $\mathcal{Q}_{X^j} \psi$ to write $\sum_{j=0}^n \mathcal{Q}_{X^j} \psi = \sum_{j=0}^n \sum_{j'=0}^n \mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} \psi$.
44. Split the double sum into its diagonal part ($j' = j$), upper-triangular part ($j < j'$), and lower-triangular part ($j' < j$): $\sum_{j=0}^n \mathcal{Q}_{X^j} \psi = \sum_{j=0}^n \mathcal{Q}_{X^j} \mathcal{Q}_{Y^j} \psi + \sum_{0 \le j < j' \le n} \mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} \psi + \sum_{0 \le j' < j \le n} \mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} \psi.$
45. Subtracting this from $\psi = \sum_{j=0}^n \mathcal{Q}_{Y^j} \psi$ yields $\psi - \sum_{j=0}^n \mathcal{Q}_{X^j} \psi = \sum_{j=0}^n (I - \mathcal{Q}_{X^j}) \mathcal{Q}_{Y^j} \psi - \sum_{0 \le j < j' \le n} \mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} \psi - \sum_{0 \le j' < j \le n} \mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} \psi.$
46. Examine the upper-triangular sum ($0 \le j < j' \le n$): renaming the pair $(j, j')$ in step 19 shows $X^j \subseteq M^{j'-1}$ and $Y^{j'} \subseteq (M^{j'-1})^\perp$, so $\mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} = 0$ for every $0 \le j < j' \le n$.
47. Thus the entire upper-triangular sum $\sum_{0 \le j < j' \le n} \mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} \psi$ vanishes identically.
48. Next examine the lower-triangular sum ($0 \le j' < j \le n$): because every orthogonal projection $\mathcal{Q}_{X^r}$ and $\mathcal{Q}_{Y^s}$ is self-adjoint, taking adjoints in the vanishing identity $\mathcal{Q}_{X^{j'}} \mathcal{Q}_{Y^j} = 0$ from step 19 preserves the zero operator norm $\|\mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}}\| = \|\mathcal{Q}_{X^{j'}} \mathcal{Q}_{Y^j}\| = 0$.
49. Hence $\mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} = 0$ for all $0 \le j' < j \le n$ as well, so the lower-triangular sum $\sum_{0 \le j' < j \le n} \mathcal{Q}_{X^j} \mathcal{Q}_{Y^{j'}} \psi$ also vanishes identically.
50. Substituting steps 47 and 49 back into step 45 simplifies the decomposition residual to the purely diagonal expression $\psi - \sum_{j=0}^n \mathcal{Q}_{X^j} \psi = \sum_{j=0}^n (I - \mathcal{Q}_{X^j}) \mathcal{Q}_{Y^j} \psi.$
51. Applying the triangle inequality in $V$ gives $\left\|\psi - \sum_{j=0}^n \mathcal{Q}_{X^j} \psi\right\| \le \sum_{j=0}^n \|(I - \mathcal{Q}_{X^j}) \mathcal{Q}_{Y^j} \psi\|$.
52. Inserting the diagonal estimate from step 41 for each $j = 0, \dots, n$ yields $\left\|\psi - \sum_{j=0}^n \mathcal{Q}_{X^j} \psi\right\| \le \sum_{j=0}^n \frac{\sqrt{j}\,\delta}{\sqrt{1 - j\delta}} \|\mathcal{Q}_{Y^j} \psi\|$.
53. Because $1 - j\delta \ge 1 - n\delta > 0$ for all $0 \le j \le n$, we can factor out the common denominator: $\left\|\psi - \sum_{j=0}^n \mathcal{Q}_{X^j} \psi\right\| \le \frac{\delta}{\sqrt{1 - n\delta}} \sum_{j=0}^n \sqrt{j} \|\mathcal{Q}_{Y^j} \psi\|.$
54. Applying the Cauchy–Schwarz inequality to the finite sum over $j = 0, \dots, n$ yields $\sum_{j=0}^n \sqrt{j} \|\mathcal{Q}_{Y^j} \psi\| \le \left(\sum_{j=0}^n j\right)^{1/2} \left(\sum_{j=0}^n \|\mathcal{Q}_{Y^j} \psi\|^2\right)^{1/2}$.
55. Using the identity $\sum_{j=0}^n j = \frac{n(n+1)}{2}$ and the Parseval identity $\sum_{j=0}^n \|\mathcal{Q}_{Y^j} \psi\|^2 = \|\psi\|^2$ from step 17 gives $\left\|\psi - \sum_{j=0}^n \mathcal{Q}_{X^j} \psi\right\| \le \frac{\sqrt{n(n+1)/2}\,\delta}{\sqrt{1 - n\delta}} \|\psi\|.$
56. Note finally that for $n = 1$, the bound reduces to $\frac{\delta}{\sqrt{1 - \delta}} \|\psi\|$, and for every $n \ge 1$ and $\delta \in (0, \frac{1}{4n})$, the denominator $\sqrt{1 - n\delta}$ exceeds $\frac{\sqrt{3}}{2}$, keeping the prefactor well defined and finite.
57. Because $\psi \in V$ was arbitrary, this completes the proof of the quantitative decomposition estimate.
