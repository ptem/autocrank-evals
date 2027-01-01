+++
title = "Quantitative decomposition error for pairwise nearly-orthogonal Hilbert subspaces"
kind = "claim"
+++

## Statement

Let $H$ be a finite-dimensional real inner-product space and let $W^0, W^1, \dots, W^k$ ($k \ge 1$) be nonzero subspaces spanning $H = W^0 + W^1 + \dots + W^k$. Suppose there exists $\varepsilon \in (0, \frac{1}{4k})$ such that for all distinct indices $i \neq j$ in $\{0, \dots, k\}$ and all $w_i \in W^i$, $w_j \in W^j$, one has $|\langle w_i, w_j \rangle| \le \varepsilon \|w_i\| \|w_j\|$. Let $\mathcal{P}_{W^j} : H \to W^j$ denote the orthogonal projection onto $W^j$. Then for every vector $\phi \in H$,
$$\left\|\phi - \sum_{j=0}^k \mathcal{P}_{W^j} \phi\right\| \le \frac{\sqrt{k(k+1)/2}\,\varepsilon}{\sqrt{1 - k\varepsilon}} \|\phi\|.$$

## Proof

1. First observe that the pairwise angle hypothesis $|\langle w_i, w_j \rangle| \le \varepsilon \|w_i\| \|w_j\|$ ($i \neq j$) is equivalent to the operator-norm bound $\|\mathcal{P}_{W^i} \mathcal{P}_{W^j}\| \le \varepsilon$ for all $i \neq j$.
2. Indeed, for any $v \in H$, setting $w_j := \mathcal{P}_{W^j} v \in W^j$ and $w_i := \mathcal{P}_{W^i} w_j \in W^i$ gives $\|w_i\|^2 = \langle w_i, w_j \rangle \le \varepsilon \|w_i\| \|w_j\|$, so $\|\mathcal{P}_{W^i} \mathcal{P}_{W^j} v\| = \|w_i\| \le \varepsilon \|w_j\| \le \varepsilon \|v\|$.
3. Next we establish a two-sided frame estimate for any sum $w = \sum_{r=0}^m w_r$ with $0 \le m \le k$ and $w_r \in W^r$.
4. Expanding the squared norm gives $\|w\|^2 = \sum_{r=0}^m \|w_r\|^2 + \sum_{0 \le r \neq s \le m} \langle w_r, w_s \rangle$.
5. For every pair $r \neq s$, the angle hypothesis and the arithmetic-geometric mean inequality give $|\langle w_r, w_s \rangle| \le \varepsilon \|w_r\| \|w_s\| \le \frac{\varepsilon}{2}(\|w_r\|^2 + \|w_s\|^2)$.
6. Summing over all $m(m+1)$ ordered pairs $(r, s)$ with $r \neq s$ counts each index $r$ exactly $2m$ times (once as first index and once as second index), yielding $\left|\sum_{r \neq s} \langle w_r, w_s \rangle\right| \le m \varepsilon \sum_{r=0}^m \|w_r\|^2$.
7. Substituting step 6 into step 4 yields the two-sided norm comparison $(1 - m\varepsilon) \sum_{r=0}^m \|w_r\|^2 \le \left\|\sum_{r=0}^m w_r\right\|^2 \le (1 + m\varepsilon) \sum_{r=0}^m \|w_r\|^2$.
8. Because $0 < \varepsilon < \frac{1}{4k}$, we have $1 - m\varepsilon \ge 1 - k\varepsilon > \frac{3}{4} > 0$ for every $0 \le m \le k$.
9. In particular, if $\sum_{r=0}^m w_r = 0$ with $w_r \in W^r$, then step 7 forces $\sum_{r=0}^m \|w_r\|^2 = 0$, so $w_r = 0$ for every $r$; thus $H = W^0 \oplus_{\mathrm{alg}} W^1 \oplus_{\mathrm{alg}} \dots \oplus_{\mathrm{alg}} W^k$ is an algebraic direct sum.
10. For each $m \in \{0, 1, \dots, k\}$, define the partial flag subspace $F^m := W^0 + W^1 + \dots + W^m \subseteq H$, with the convention $F^{-1} := \{0\}$.
11. Note that $F^0 \subsetneq F^1 \subsetneq \dots \subsetneq F^k = H$ is a strictly increasing chain of subspaces because each $W^j$ is nonzero and $W^j \cap F^{j-1} = \{0\}$ by step 9.
12. Define the orthogonalized subspaces $U^0 := F^0 = W^0$, and for each $1 \le j \le k$, set $U^j := F^j \cap (F^{j-1})^\perp$.
13. Let us verify that $U^0, U^1, \dots, U^k$ are pairwise orthogonal and span $H$.
14. If $0 \le j' < j \le k$, then $U^{j'} \subseteq F^{j'} \subseteq F^{j-1}$ whereas $U^j \subseteq (F^{j-1})^\perp$, so $U^{j'} \perp U^j$.
15. Furthermore, for every $0 \le m \le k$, induction on $m$ shows $F^m = U^0 \oplus U^1 \oplus \dots \oplus U^m$: this is immediate for $m = 0$, and for $m \ge 1$ any $x \in F^m$ decomposes uniquely as $x = \mathcal{P}_{F^{m-1}} x + (x - \mathcal{P}_{F^{m-1}} x)$ with $\mathcal{P}_{F^{m-1}} x \in F^{m-1}$ and $x - \mathcal{P}_{F^{m-1}} x \in F^m \cap (F^{m-1})^\perp = U^m$.
16. Setting $m = k$ yields the orthogonal direct-sum decomposition $H = U^0 \oplus U^1 \oplus \dots \oplus U^k$.
17. Writing $\mathcal{P}_{U^j} : H \to U^j$ for the orthogonal projection onto $U^j$, every $\phi \in H$ satisfies $\phi = \sum_{j=0}^k \mathcal{P}_{U^j} \phi$ and $\|\phi\|^2 = \sum_{j=0}^k \|\mathcal{P}_{U^j} \phi\|^2$.
18. Next record the fundamental vanishing property of mixed projections for indices $j' < j$: for every $0 \le j' < j \le k$, we have $W^{j'} \subseteq F^{j'} \subseteq F^{j-1}$ and $U^j \subseteq (F^{j-1})^\perp$.
19. Consequently $W^{j'} \perp U^j$ whenever $j' < j$, which means the product of orthogonal projections satisfies $\mathcal{P}_{W^{j'}} \mathcal{P}_{U^j} = 0$ for all $0 \le j' < j \le k$.
20. We now bound the distance between $U^j$ and $W^j$, specifically establishing $\|(I - \mathcal{P}_{W^j}) \mathcal{P}_{U^j}\| \le \frac{\sqrt{j}\,\varepsilon}{\sqrt{1 - j\varepsilon}}$ for every $0 \le j \le k$.
21. For $j = 0$, $U^0 = W^0$, so $(I - \mathcal{P}_{W^0}) \mathcal{P}_{U^0} = 0$, which satisfies the claimed bound $0 \le 0$.
22. Fix $j \in \{1, \dots, k\}$ and an arbitrary unit vector $u \in U^j$ ($\|u\| = 1$).
23. Because $u \in U^j \subseteq F^j = W^0 + \dots + W^j$, step 9 gives a unique expansion $u = \sum_{r=0}^j w_r$ with $w_r \in W^r$.
24. Split this sum as $u = w_j + z$, where $z := \sum_{r=0}^{j-1} w_r \in F^{j-1}$.
25. Because $u \in U^j \subseteq (F^{j-1})^\perp$ and $z \in F^{j-1}$, we have $\langle u, z \rangle = 0$.
26. Taking the inner product of $u = w_j + z$ with $u$ gives $1 = \|u\|^2 = \langle u, w_j \rangle + \langle u, z \rangle = \langle u, w_j \rangle$.
27. Taking the inner product of $w_j = u - z$ with itself using $\langle u, z \rangle = 0$ yields the Pythagorean identity $\|w_j\|^2 = \|u\|^2 + \|z\|^2 = 1 + \|z\|^2$.
28. In particular $\|w_j\| \ge 1 > 0$. If $z = 0$, then $u = w_j \in W^j$, so $(I - \mathcal{P}_{W^j}) u = 0$ and the bound holds trivially.
29. Assume now that $z \neq 0$, so $\|z\| > 0$. Taking the inner product of $w_j = u - z$ with $z$ and using $\langle u, z \rangle = 0$ gives $\langle w_j, z \rangle = -\|z\|^2$.
30. Expanding $z = \sum_{r=0}^{j-1} w_r$ and applying the pairwise angle hypothesis $|\langle w_j, w_r \rangle| \le \varepsilon \|w_j\| \|w_r\|$ for each $0 \le r \le j - 1$ yields $\|z\|^2 = |\langle w_j, z \rangle| \le \sum_{r=0}^{j-1} |\langle w_j, w_r \rangle| \le \varepsilon \|w_j\| \sum_{r=0}^{j-1} \|w_r\|$.
31. By the Cauchy–Schwarz inequality on $\mathbb{R}^j$, $\sum_{r=0}^{j-1} \|w_r\| \le \sqrt{j} \left(\sum_{r=0}^{j-1} \|w_r\|^2\right)^{1/2}$.
32. On the other hand, applying the lower frame bound of step 7 to $z = \sum_{r=0}^{j-1} w_r$ (with $m = j - 1$) gives $(1 - (j - 1)\varepsilon) \sum_{r=0}^{j-1} \|w_r\|^2 \le \|z\|^2$.
33. Since $1 - (j - 1)\varepsilon \ge 1 - j\varepsilon > 0$, we obtain $\left(\sum_{r=0}^{j-1} \|w_r\|^2\right)^{1/2} \le \frac{\|z\|}{\sqrt{1 - j\varepsilon}}$.
34. Substituting steps 31 and 33 into step 30 gives $\|z\|^2 \le \frac{\sqrt{j}\,\varepsilon}{\sqrt{1 - j\varepsilon}} \|w_j\| \|z\|$.
35. Dividing both sides by $\|z\| > 0$ yields the ratio estimate $\frac{\|z\|}{\|w_j\|} \le \frac{\sqrt{j}\,\varepsilon}{\sqrt{1 - j\varepsilon}}$.
36. Now compute $\|(I - \mathcal{P}_{W^j}) u\|^2 = \|u\|^2 - \|\mathcal{P}_{W^j} u\|^2 = 1 - \|\mathcal{P}_{W^j} u\|^2$.
37. Because $w_j \in W^j$ is nonzero and $\mathcal{P}_{W^j}$ is self-adjoint, step 26 gives $1 = \langle u, w_j \rangle = \langle u, \mathcal{P}_{W^j} w_j \rangle = \langle \mathcal{P}_{W^j} u, w_j \rangle \le \|\mathcal{P}_{W^j} u\| \|w_j\|$.
38. Therefore $\|\mathcal{P}_{W^j} u\| \ge \frac{1}{\|w_j\|}$, which implies $\|(I - \mathcal{P}_{W^j}) u\|^2 \le 1 - \frac{1}{\|w_j\|^2} = \frac{\|w_j\|^2 - 1}{\|w_j\|^2}$.
39. Substituting $\|w_j\|^2 - 1 = \|z\|^2$ from step 27 and applying step 35 yields $\|(I - \mathcal{P}_{W^j}) u\|^2 \le \frac{\|z\|^2}{\|w_j\|^2} \le \frac{j \varepsilon^2}{1 - j\varepsilon}$.
40. Taking square roots gives $\|(I - \mathcal{P}_{W^j}) u\| \le \frac{\sqrt{j}\,\varepsilon}{\sqrt{1 - j\varepsilon}}$ for every unit vector $u \in U^j$.
41. By homogeneity of the norm on $U^j$, $\|(I - \mathcal{P}_{W^j}) \mathcal{P}_{U^j} v\| \le \frac{\sqrt{j}\,\varepsilon}{\sqrt{1 - j\varepsilon}} \|\mathcal{P}_{U^j} v\| \le \frac{\sqrt{j}\,\varepsilon}{\sqrt{1 - j\varepsilon}} \|v\|$ for every $v \in H$ and every $0 \le j \le k$.
42. We also record an upper bound on the cross-projection norm $\|\mathcal{P}_{W^j} \mathcal{P}_{U^{j'}}\|$ for distinct indices, before assembling the full decomposition error.
43. For any $\phi \in H$, expand $\phi = \sum_{j'=0}^k \mathcal{P}_{U^{j'}} \phi$ (step 17) inside each projection $\mathcal{P}_{W^j} \phi$ to write $\sum_{j=0}^k \mathcal{P}_{W^j} \phi = \sum_{j=0}^k \sum_{j'=0}^k \mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} \phi$.
44. Split the double sum into its diagonal part ($j' = j$), upper-triangular part ($j < j'$), and lower-triangular part ($j' < j$): $\sum_{j=0}^k \mathcal{P}_{W^j} \phi = \sum_{j=0}^k \mathcal{P}_{W^j} \mathcal{P}_{U^j} \phi + \sum_{0 \le j < j' \le k} \mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} \phi + \sum_{0 \le j' < j \le k} \mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} \phi.$
45. Subtracting this from $\phi = \sum_{j=0}^k \mathcal{P}_{U^j} \phi$ yields $\phi - \sum_{j=0}^k \mathcal{P}_{W^j} \phi = \sum_{j=0}^k (I - \mathcal{P}_{W^j}) \mathcal{P}_{U^j} \phi - \sum_{0 \le j < j' \le k} \mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} \phi - \sum_{0 \le j' < j \le k} \mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} \phi.$
46. Examine the upper-triangular sum ($0 \le j < j' \le k$): renaming the pair $(j, j')$ in step 19 shows $W^j \subseteq F^{j'-1}$ and $U^{j'} \subseteq (F^{j'-1})^\perp$, so $\mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} = 0$ for every $0 \le j < j' \le k$.
47. Thus the entire upper-triangular sum $\sum_{0 \le j < j' \le k} \mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} \phi$ vanishes identically.
48. Next examine the lower-triangular sum ($0 \le j' < j \le k$): because every orthogonal projection $\mathcal{P}_{W^r}$ and $\mathcal{P}_{U^s}$ is self-adjoint, taking adjoints in the vanishing identity $\mathcal{P}_{W^{j'}} \mathcal{P}_{U^j} = 0$ from step 19 preserves the zero operator norm $\|\mathcal{P}_{W^j} \mathcal{P}_{U^{j'}}\| = \|\mathcal{P}_{W^{j'}} \mathcal{P}_{U^j}\| = 0$.
49. Hence $\mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} = 0$ for all $0 \le j' < j \le k$ as well, so the lower-triangular sum $\sum_{0 \le j' < j \le k} \mathcal{P}_{W^j} \mathcal{P}_{U^{j'}} \phi$ also vanishes identically.
50. Substituting steps 47 and 49 back into step 45 simplifies the decomposition residual to the purely diagonal expression $\phi - \sum_{j=0}^k \mathcal{P}_{W^j} \phi = \sum_{j=0}^k (I - \mathcal{P}_{W^j}) \mathcal{P}_{U^j} \phi.$
51. Applying the triangle inequality in $H$ gives $\left\|\phi - \sum_{j=0}^k \mathcal{P}_{W^j} \phi\right\| \le \sum_{j=0}^k \|(I - \mathcal{P}_{W^j}) \mathcal{P}_{U^j} \phi\|$.
52. Inserting the diagonal estimate from step 41 for each $j = 0, \dots, k$ yields $\left\|\phi - \sum_{j=0}^k \mathcal{P}_{W^j} \phi\right\| \le \sum_{j=0}^k \frac{\sqrt{j}\,\varepsilon}{\sqrt{1 - j\varepsilon}} \|\mathcal{P}_{U^j} \phi\|$.
53. Because $1 - j\varepsilon \ge 1 - k\varepsilon > 0$ for all $0 \le j \le k$, we can factor out the common denominator: $\left\|\phi - \sum_{j=0}^k \mathcal{P}_{W^j} \phi\right\| \le \frac{\varepsilon}{\sqrt{1 - k\varepsilon}} \sum_{j=0}^k \sqrt{j} \|\mathcal{P}_{U^j} \phi\|.$
54. Applying the Cauchy–Schwarz inequality to the finite sum over $j = 0, \dots, k$ yields $\sum_{j=0}^k \sqrt{j} \|\mathcal{P}_{U^j} \phi\| \le \left(\sum_{j=0}^k j\right)^{1/2} \left(\sum_{j=0}^k \|\mathcal{P}_{U^j} \phi\|^2\right)^{1/2}$.
55. Using the identity $\sum_{j=0}^k j = \frac{k(k+1)}{2}$ and the Parseval identity $\sum_{j=0}^k \|\mathcal{P}_{U^j} \phi\|^2 = \|\phi\|^2$ from step 17 gives $\left\|\phi - \sum_{j=0}^k \mathcal{P}_{W^j} \phi\right\| \le \frac{\sqrt{k(k+1)/2}\,\varepsilon}{\sqrt{1 - k\varepsilon}} \|\phi\|.$
56. Note finally that for $k = 1$, the bound reduces to $\frac{\varepsilon}{\sqrt{1 - \varepsilon}} \|\phi\|$, and for every $k \ge 1$ and $\varepsilon \in (0, \frac{1}{4k})$, the denominator $\sqrt{1 - k\varepsilon}$ exceeds $\frac{\sqrt{3}}{2}$, keeping the prefactor well defined and finite.
57. Because $\phi \in H$ was arbitrary, this completes the proof of the quantitative decomposition estimate.
