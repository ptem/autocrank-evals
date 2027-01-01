+++
title = "Uniform polynomial growth bound from rapid-decay test-function boundedness"
kind = "claim"
+++

## Statement

Let $d \ge 1$ and write $\mathcal{R}(\mathbb{R}^d)$ for the Fréchet space of all smooth functions $g \in C^\infty(\mathbb{R}^d)$ satisfying $\|g\|_{N, \alpha} := \sup_{x \in \mathbb{R}^d} (1 + |x|)^N |\partial^\alpha g(x)| < \infty$ for every integer $N \ge 0$ and multi-index $\alpha \in \mathbb{Z}_{\ge 0}^d$. Let $I$ be a nonempty index set and let $(w_i)_{i \in I}$ be a family of continuous complex-valued functions $w_i \in C(\mathbb{R}^d)$. Suppose that for every test function $g \in \mathcal{R}(\mathbb{R}^d)$,
$$\sup_{i \in I} \sup_{x \in \mathbb{R}^d} |w_i(x) g(x)| < \infty.$$
Then there exist an integer $M \ge 0$ and a constant $C > 0$ such that
$$\sup_{i \in I} \sup_{x \in \mathbb{R}^d} (1 + |x|)^{-M} |w_i(x)| \le C.$$

## Proof

1. First construct a smooth compactly supported radial bump function $\chi \in C_c^\infty(\mathbb{R}^d)$ supported inside the open unit ball $B(0, 1) := \{x \in \mathbb{R}^d : |x| < 1\}$ with $\chi(0) = 1$ and $0 \le \chi(x) \le 1$ everywhere.
2. Explicitly, let $\eta(t) := \exp(-1/t)$ for $t > 0$ and $\eta(t) := 0$ for $t \le 0$.
3. By induction on $k \ge 0$, for $t > 0$ the $k$-th derivative $\eta^{(k)}(t) = P_k(1/t) e^{-1/t}$ for a polynomial $P_k$, so $\lim_{t \to 0^+} \eta^{(k)}(t) = 0$; hence $\eta \in C^\infty(\mathbb{R})$ with $\eta^{(k)}(0) = 0$ for all $k \ge 0$.
4. Define $\chi(x) := \frac{\eta(1/2 - |x|^2)}{\eta(1/2)}$ for $x \in \mathbb{R}^d$.
5. Because $|x|^2 = \sum_{j=1}^d x_j^2$ is smooth on $\mathbb{R}^d$, $\chi \in C^\infty(\mathbb{R}^d)$, $\chi(0) = 1$, $0 \le \chi(x) \le 1$ everywhere, and $\chi(x) = 0$ whenever $|x| \ge 1/\sqrt{2}$, so $\operatorname{supp}(\chi) \subseteq \overline{B(0, 1/\sqrt{2})} \subset B(0, 1)$.
6. For every multi-index $\alpha \in \mathbb{Z}_{\ge 0}^d$, set $K_\alpha := \sup_{y \in \mathbb{R}^d} |\partial^\alpha \chi(y)| < \infty$ (finite by compactness of $\operatorname{supp}(\chi)$).
7. Record also the elementary weight comparison on any translated unit ball $B(x_0, 1)$ ($x_0 \in \mathbb{R}^d$): for every $x \in B(x_0, 1)$, the triangle inequality gives $|x| \le |x_0| + |x - x_0| < |x_0| + 1$.
8. Hence $1 + |x| \le 2 + |x_0| \le 2(1 + |x_0|)$ for all $x \in B(x_0, 1)$.
9. Likewise, $|x_0| \le |x| + |x - x_0| < |x| + 1$, giving $1 + |x_0| \le 2(1 + |x|)$ for all $x \in B(x_0, 1)$.
10. Combining steps 8 and 9, we have the two-sided comparison $\frac{1}{2}(1 + |x_0|) \le 1 + |x| \le 2(1 + |x_0|)$ for every $x \in B(x_0, 1)$.
11. Next verify a sufficient criterion for a disjointly supported series of translated bumps to belong to $\mathcal{R}(\mathbb{R}^d)$.
12. Suppose $(x_n)_{n \ge 1}$ is any sequence of points in $\mathbb{R}^d$ satisfying the separation condition $|x_m - x_n| \ge 3$ for all $m \neq n$, and $(c_n)_{n \ge 1}$ is a sequence of scalars such that for every integer $N \ge 0$, $\sup_{n \ge 1} |c_n| (1 + |x_n|)^N < \infty$.
13. Define the function $g(x) := \sum_{n=1}^\infty c_n \chi(x - x_n)$ for $x \in \mathbb{R}^d$.
14. Observe that the open unit balls $B(x_n, 1)$ ($n \ge 1$) are pairwise disjoint: if $x \in B(x_m, 1) \cap B(x_n, 1)$ for $m \neq n$, then $|x_m - x_n| \le |x_m - x| + |x - x_n| < 2$, contradicting $|x_m - x_n| \ge 3$.
15. In fact, the separation condition $|x_m - x_n| \ge 3$ for all $m \neq n$ ensures that for every $x_0 \in \mathbb{R}^d$, the open ball $B(x_0, 1/2)$ intersects at most one ball $B(x_n, 1)$.
16. With $|x_m - x_n| \ge 3$ for all $m \neq n$, if $y \in B(x_0, 1/2) \cap B(x_m, 1)$ and $z \in B(x_0, 1/2) \cap B(x_n, 1)$, then $|x_m - x_n| \le |x_m - y| + |y - x_0| + |x_0 - z| + |z - x_n| < 1 + 1/2 + 1/2 + 1 = 3$, forcing $m = n$.
17. Therefore, on every open ball $B(x_0, 1/2)$, at most one term of the sum $g(x) = \sum_{n=1}^\infty c_n \chi(x - x_n)$ is not identically zero.
18. It follows immediately that $g \in C^\infty(\mathbb{R}^d)$ and that for every multi-index $\alpha \in \mathbb{Z}_{\ge 0}^d$ and every $x \in \mathbb{R}^d$, $\partial^\alpha g(x) = \sum_{n=1}^\infty c_n (\partial^\alpha \chi)(x - x_n)$ has at most one nonzero summand.
19. Now check that $\|g\|_{N, \alpha} < \infty$ for every integer $N \ge 0$ and multi-index $\alpha \in \mathbb{Z}_{\ge 0}^d$.
20. Fix $N \ge 0$ and $\alpha \in \mathbb{Z}_{\ge 0}^d$, and take any $x \in \mathbb{R}^d$.
21. If $x \notin \bigcup_{n=1}^\infty B(x_n, 1)$, then $\partial^\alpha g(x) = 0$, so $(1 + |x|)^N |\partial^\alpha g(x)| = 0$.
22. Otherwise $x$ belongs to a unique ball $B(x_n, 1)$, where $\partial^\alpha g(x) = c_n (\partial^\alpha \chi)(x - x_n)$.
23. Applying step 8 ($1 + |x| \le 2(1 + |x_n|)$) and step 6 ($|\partial^\alpha \chi(x - x_n)| \le K_\alpha$) gives $(1 + |x|)^N |\partial^\alpha g(x)| \le 2^N K_\alpha \, |c_n| (1 + |x_n|)^N.$
24. Taking the supremum over $x \in \mathbb{R}^d$ yields $\|g\|_{N, \alpha} \le 2^N K_\alpha \sup_{n \ge 1} |c_n| (1 + |x_n|)^N < \infty$ by step 12.
25. Thus $g \in \mathcal{R}(\mathbb{R}^d)$, and at each center $x_n$ we have $g(x_n) = c_n \chi(0) = c_n$.
26. We now prove the claimed uniform polynomial growth bound by contradiction.
27. Suppose for contradiction that no such integer $M \ge 0$ and constant $C > 0$ exist.
28. This means that for every integer $n \ge 1$, the double supremum is infinite: $\sup_{i \in I} \sup_{x \in \mathbb{R}^d} (1 + |x|)^{-n} |w_i(x)| = +\infty.$
29. We construct recursively a sequence of indices $(i_n)_{n \ge 1}$ in $I$ and points $(x_n)_{n \ge 1}$ in $\mathbb{R}^d$ such that for every $n \ge 1$:
30. (a) $|w_{i_n}(x_n)| \ge n (1 + |x_n|)^n$; and
31. (b) $|x_1| \ge 1$ and $|x_n| \ge |x_{n-1}| + 3$ for every $n \ge 2$.
32. For $n = 1$, because $\sup_{i \in I} \sup_{x \in \mathbb{R}^d} (1 + |x|)^{-1} |w_i(x)| = +\infty$ while every continuous function $w_i$ is bounded on the compact closed ball $\overline{B(0, 1)}$, choose $i_1 \in I$ and $x_1 \in \mathbb{R}^d$ with $|x_1| \ge 1$ and $|w_{i_1}(x_1)| \ge 1 \cdot (1 + |x_1|)$.
33. For the inductive step $n \ge 2$, suppose $x_1, \dots, x_{n-1}$ have been selected, and set $R_n := |x_{n-1}| + 3$.
34. Because the closed ball $\overline{B(0, R_n)}$ is compact and each $w_i \in C(\mathbb{R}^d)$ is continuous, the continuous functions $w_i$ cannot produce an infinite supremum on $\overline{B(0, R_n)}$, so step 28 forces $\sup_{i \in I} \sup_{|x| \ge R_n} (1 + |x|)^{-n} |w_i(x)| = +\infty$.
35. Choose $i_n \in I$ and $x_n \in \mathbb{R}^d$ with $|x_n| \ge R_n = |x_{n-1}| + 3$ such that $(1 + |x_n|)^{-n} |w_{i_n}(x_n)| \ge n$, i.e., $|w_{i_n}(x_n)| \ge n (1 + |x_n|)^n$.
36. Check the separation condition for the resulting sequence $(x_n)_{n \ge 1}$: for any $1 \le m < n$, step 31 gives $|x_n| - |x_m| \ge 3(n - m) \ge 3$, so by the reverse triangle inequality $|x_n - x_m| \ge |x_n| - |x_m| \ge 3$.
37. Also notice that $|x_n| \ge 3n - 2$ for every $n \ge 1$, so $1 + |x_n| \to \infty$ as $n \to \infty$.
38. Now define the scalar coefficients $c_n := (1 + |x_n|)^{-n}$ for each $n \ge 1$, and form the gliding-hump test function $g(x) := \sum_{n=1}^\infty c_n \chi(x - x_n)$.
39. Let us verify that $(c_n)_{n \ge 1}$ satisfies the rapid-decay hypothesis of step 12 for every integer $N \ge 0$.
40. Fix any integer $N \ge 0$. For all $n \ge N$, we have $N - n \le 0$ and $1 + |x_n| \ge 1$, so $|c_n| (1 + |x_n|)^N = (1 + |x_n|)^{N - n} \le 1$.
41. For the finitely many indices $1 \le n < N$, the values $|c_n|(1 + |x_n|)^N$ have a finite maximum $A_N := \max_{1 \le n < N} (1 + |x_n|)^{N - n}$ (with $A_0 = A_1 := 1$).
42. Thus $\sup_{n \ge 1} |c_n| (1 + |x_n|)^N \le \max(1, A_N) < \infty$ for every integer $N \ge 0$.
43. By steps 16, 25, and 36, the function $g(x) = \sum_{n=1}^\infty (1 + |x_n|)^{-n} \chi(x - x_n)$ belongs to $\mathcal{R}(\mathbb{R}^d)$, and $g(x_n) = (1 + |x_n|)^{-n}$ for every $n \ge 1$.
44. Now evaluate the weighted product $|w_{i_n}(x_n) g(x_n)|$ at each chosen pair $(i_n, x_n)$ using step 30: $|w_{i_n}(x_n) g(x_n)| = (1 + |x_n|)^{-n} |w_{i_n}(x_n)| \ge n.$
45. Taking the supremum over all $i \in I$ and $x \in \mathbb{R}^d$ yields $\sup_{i \in I} \sup_{x \in \mathbb{R}^d} |w_i(x) g(x)| \ge \sup_{n \ge 1} |w_{i_n}(x_n) g(x_n)| \ge \sup_{n \ge 1} n = +\infty.$
46. This directly contradicts the hypothesis that $\sup_{i \in I} \sup_{x \in \mathbb{R}^d} |w_i(x) g(x)| < \infty$ for every $g \in \mathcal{R}(\mathbb{R}^d)$.
47. Therefore the contradiction assumption of step 27 is false, so there exist an integer $M \ge 0$ and a constant $C > 0$ such that $\sup_{i \in I} \sup_{x \in \mathbb{R}^d} (1 + |x|)^{-M} |w_i(x)| \le C$.
48. This completes the proof.
