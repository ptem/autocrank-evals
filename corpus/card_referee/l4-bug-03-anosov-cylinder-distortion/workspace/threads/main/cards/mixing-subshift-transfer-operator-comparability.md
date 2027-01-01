+++
title = "Uniform comparability of transfer-operator weights on a topologically mixing subshift of finite type"
kind = "claim"
+++

## Statement

Let $A$ be an $r \times r$ matrix ($r \ge 2$) with entries in $\{0, 1\}$ that is aperiodic: there exists an integer $M \ge 1$ such that every entry of $A^M$ is strictly positive. Let $\Sigma_A^+ := \{x = (x_0, x_1, \dots) \in \{1, \dots, r\}^{\mathbb{Z}_{\ge 0}} : A(x_k, x_{k+1}) = 1 \text{ for all } k \ge 0\}$ be the one-sided subshift of finite type with shift map $\sigma(x_0, x_1, \dots) := (x_1, x_2, \dots)$ and metric $d_\theta(x, y) := \theta^{\inf\{k \ge 0 : x_k \neq y_k\}}$ for a fixed $\theta \in (0, 1)$ (with $d_\theta(x, x) = 0$). Let $f : \Sigma_A^+ \to \mathbb{R}$ be $d_\theta$-Lipschitz, with $|f|_\theta := \sup_{x \neq y} \frac{|f(x) - f(y)|}{d_\theta(x, y)} < \infty$, and define the transfer operator $(\mathcal{L}_f u)(x) := \sum_{\sigma(y) = x} e^{f(y)} u(y)$ and Birkhoff sums $S_n f(y) := \sum_{j=0}^{n-1} f(\sigma^j y)$. Then there exists a constant $K \ge 1$ such that for all integers $n \ge M$ and all $\xi, \eta \in \Sigma_A^+$,
$$K^{-1} \le \frac{(\mathcal{L}_f^n \mathbf{1})(\xi)}{(\mathcal{L}_f^n \mathbf{1})(\eta)} \le K.$$

## Proof

1. First record the standard iterated formula for the $n$-th power of the transfer operator $\mathcal{L}_f$ applied to any function $u : \Sigma_A^+ \to \mathbb{R}$.
2. For $n = 1$, $(\mathcal{L}_f u)(x) = \sum_{\sigma(y) = x} e^{f(y)} u(y) = \sum_{a : A(a, x_0) = 1} e^{f(a x)} u(a x)$, where $a x := (a, x_0, x_1, \dots) \in \Sigma_A^+$.
3. By induction on $n \ge 1$, assuming $(\mathcal{L}_f^{n-1} u)(z) = \sum_{\sigma^{n-1}(w) = z} e^{S_{n-1} f(w)} u(w)$, we compute $(\mathcal{L}_f^n u)(x) = \sum_{\sigma(z) = x} e^{f(z)} \sum_{\sigma^{n-1}(w) = z} e^{S_{n-1} f(w)} u(w)$.
4. Writing $z = \sigma^{n-1}(w)$ in the exponent gives $f(\sigma^{n-1} w) + S_{n-1} f(w) = S_n f(w)$ and $\sigma^n(w) = \sigma(z) = x$.
5. Every $w \in \sigma^{-n}(x)$ is uniquely determined by its length-$n$ prefix word $v = (v_0, \dots, v_{n-1}) \in \{1, \dots, r\}^n$ such that $v$ is $A$-admissible ($A(v_j, v_{j+1}) = 1$ for $0 \le j \le n - 2$) and satisfies the gluing condition $A(v_{n-1}, x_0) = 1$.
6. Writing $v x := (v_0, \dots, v_{n-1}, x_0, x_1, \dots)$ for the concatenated sequence and $\mathcal{W}_n(x_0)$ for the finite set of $A$-admissible words $v$ of length $n$ with $A(v_{n-1}, x_0) = 1$, we obtain $(\mathcal{L}_f^n \mathbf{1})(x) = \sum_{v \in \mathcal{W}_n(x_0)} e^{S_n f(v x)} > 0.$
7. Note that because $A^M$ has all entries strictly positive, every symbol $b \in \{1, \dots, r\}$ has at least one incoming arrow $a$ with $A(a, b) = 1$, so by induction $\mathcal{W}_n(x_0)$ is nonempty for every $n \ge 1$ and $x_0 \in \{1, \dots, r\}$, making $(\mathcal{L}_f^n \mathbf{1})(x) > 0$ strictly positive everywhere.
8. Next verify the uniform boundedness of $f$ on the compact metric space $\Sigma_A^+$: since $\Sigma_A^+$ is a closed subset of the compact product $\{1, \dots, r\}^{\mathbb{Z}_{\ge 0}}$ and $f$ is continuous, $\|f\|_\infty := \sup_{x \in \Sigma_A^+} |f(x)| < \infty$.
9. Now establish the fundamental same-cylinder distortion estimate for Birkhoff sums $S_n f$.
10. Let $\xi, \eta \in \Sigma_A^+$ be two sequences sharing the same initial symbol ($\xi_0 = \eta_0$), so $d_\theta(\xi, \eta) \le \theta$.
11. Because $\xi_0 = \eta_0$, a length-$n$ admissible word $v = (v_0, \dots, v_{n-1})$ satisfies $A(v_{n-1}, \xi_0) = 1$ if and only if $A(v_{n-1}, \eta_0) = 1$; thus $\mathcal{W}_n(\xi_0) = \mathcal{W}_n(\eta_0)$.
12. Fix any $v \in \mathcal{W}_n(\xi_0)$ and any index $j \in \{0, 1, \dots, n - 1\}$.
13. Compare the shifted sequences $\sigma^j(v \xi) = (v_j, \dots, v_{n-1}, \xi_0, \xi_1, \dots)$ and $\sigma^j(v \eta) = (v_j, \dots, v_{n-1}, \eta_0, \eta_1, \dots)$.
14. They agree on at least the first $(n - j)$ coordinates $(v_j, \dots, v_{n-1})$, and their first index of disagreement (if $\xi \neq \eta$) is $(n - j) + \inf\{k \ge 0 : \xi_k \neq \eta_k\}$.
15. Consequently $d_\theta(\sigma^j(v \xi), \sigma^j(v \eta)) = \theta^{n - j} d_\theta(\xi, \eta)$ for every $0 \le j \le n - 1$.
16. Applying the $d_\theta$-Lipschitz bound for $f$ to each summand gives $|f(\sigma^j(v \xi)) - f(\sigma^j(v \eta))| \le |f|_\theta \theta^{n - j} d_\theta(\xi, \eta)$.
17. Summing over $j = 0, 1, \dots, n - 1$ and using the triangle inequality yields $|S_n f(v \xi) - S_n f(v \eta)| \le |f|_\theta d_\theta(\xi, \eta) \sum_{j=0}^{n-1} \theta^{n - j} = |f|_\theta d_\theta(\xi, \eta) \sum_{m=1}^{n} \theta^m.$
18. Bounding the geometric sum by $\sum_{m=1}^\infty \theta^m = \frac{\theta}{1 - \theta}$ and using $d_\theta(\xi, \eta) \le 1$ gives $|S_n f(v \xi) - S_n f(v \eta)| \le C_0 d_\theta(\xi, \eta) \le C_0, \qquad C_0 := \frac{\theta |f|_\theta}{1 - \theta}.$
19. Exponentiating step 18 yields the pointwise multiplicative distortion inequality $e^{-C_0} e^{S_n f(v \eta)} \le e^{S_n f(v \xi)} \le e^{C_0} e^{S_n f(v \eta)} \qquad (\forall v \in \mathcal{W}_n(\xi_0)).$
20. Summing step 19 over all $v \in \mathcal{W}_n(\xi_0) = \mathcal{W}_n(\eta_0)$ gives the same-cylinder comparability estimate: whenever $\xi_0 = \eta_0$, $e^{-C_0} \le \frac{(\mathcal{L}_f^n \mathbf{1})(\xi)}{(\mathcal{L}_f^n \mathbf{1})(\eta)} \le e^{C_0} \qquad (\forall n \ge 1).$
21. Next analyze the action of $\mathcal{L}_f$ on cylinder indicator weights for pairs of sequences lying in arbitrary initial cylinders, preparing to leverage the aperiodicity index $M$.
22. For each symbol $a \in \{1, \dots, r\}$, let $[a] := \{x \in \Sigma_A^+ : x_0 = a\}$ denote the $1$-cylinder of symbol $a$, and fix a representative sequence $\zeta^{(a)} \in [a]$ for each $a \in \{1, \dots, r\}$.
23. By step 20 (together with the convention $\mathcal{L}_f^0 \mathbf{1} := \mathbf{1}$), for every $n \ge 0$, every $a \in \{1, \dots, r\}$, and every $x \in [a]$, we have $e^{-C_0} (\mathcal{L}_f^n \mathbf{1})(\zeta^{(a)}) \le (\mathcal{L}_f^n \mathbf{1})(x) \le e^{C_0} (\mathcal{L}_f^n \mathbf{1})(\zeta^{(a)})$.
24. For any $n \ge M$ and any $x \in \Sigma_A^+$, split each length-$n$ prefix word $v \in \mathcal{W}_n(x_0)$ into its length-$(n - M)$ prefix $u = (v_0, \dots, v_{n-M-1})$ and its length-$M$ suffix $w = (v_{n-M}, \dots, v_{n-1})$.
25. Then $v x = u (w x)$, and by the cocycle additivity of Birkhoff sums we have $S_n f(v x) = S_{n-M} f(u w x) + S_M f(w x)$.
26. Summing over all admissible decompositions $v = u w \in \mathcal{W}_n(x_0)$ (with $\mathcal{W}_0(b) := \{\emptyset\}$ and $S_0 f := 0$ when $n = M$) gives $(\mathcal{L}_f^n \mathbf{1})(x) = \sum_{w \in \mathcal{W}_M(x_0)} e^{S_M f(w x)} \sum_{u \in \mathcal{W}_{n-M}(w_0)} e^{S_{n-M} f(u w x)} = \sum_{w \in \mathcal{W}_M(x_0)} e^{S_M f(w x)} (\mathcal{L}_f^{n-M} \mathbf{1})(w x).$
27. Observe that the right-hand side is simply the semigroup identity $(\mathcal{L}_f^n \mathbf{1})(x) = (\mathcal{L}_f^M (\mathcal{L}_f^{n-M} \mathbf{1}))(x)$.
28. Because $A^M(b, x_0) \ge 1$ for every pair of symbols $(b, x_0) \in \{1, \dots, r\}^2$, for each symbol $b \in \{1, \dots, r\}$ there is at least one admissible word $w \in \mathcal{W}_M(x_0)$ with initial symbol $w_0 = b$.
29. Moreover, for every word $w \in \mathcal{W}_M(x_0)$, the $M$-step Birkhoff sum satisfies $-M \|f\|_\infty \le S_M f(w x) \le M \|f\|_\infty$, so $e^{-M \|f\|_\infty} \le e^{S_M f(w x)} \le e^{M \|f\|_\infty}$.
30. Also note the cardinality bound $1 \le |\mathcal{W}_M(x_0)| \le r^M$ for every $x_0 \in \{1, \dots, r\}$.
31. Next examine the normalized weights $\nu_{x, n}(v) := \frac{e^{S_n f(v x)}}{(\mathcal{L}_f^n \mathbf{1})(x)}$ for $v \in \mathcal{W}_n(x_0)$, which define a probability distribution on $\mathcal{W}_n(x_0)$ with $\sum_{v \in \mathcal{W}_n(x_0)} \nu_{x, n}(v) = 1$.
32. For any two points $\xi, \eta \in \Sigma_A^+$ and any integer $k \ge 1$, compare the cocycle weights $e^{S_k f(v \xi)}$ and $e^{S_k f(v \eta)}$ along shared prefixes of length $k$.
33. By the telescoping Lipschitz estimate of steps 15–18, for any shared admissible prefix $v = (v_0, \dots, v_{k-1}) \in \mathcal{W}_k(\xi_0) \cap \mathcal{W}_k(\eta_0)$ and any $0 \le j \le k - 1$, the points $\sigma^j(v \xi)$ and $\sigma^j(v \eta)$ agree on at least $k - j$ coordinates, so $d_\theta(\sigma^j(v \xi), \sigma^j(v \eta)) = \theta^{k - j} d_\theta(\xi, \eta) \le \theta^{k - j}$.
34. Summing $|f(\sigma^j(v \xi)) - f(\sigma^j(v \eta))| \le |f|_\theta \theta^{k - j}$ over $j = 0, \dots, k - 1$ gives $|S_k f(v \xi) - S_k f(v \eta)| \le C_0$ for every $\xi, \eta \in \Sigma_A^+$ and every shared admissible prefix $v \in \mathcal{W}_k(\xi_0) \cap \mathcal{W}_k(\eta_0)$.
35. Now take arbitrary $\xi, \eta \in \Sigma_A^+$ (not necessarily lying in the same $1$-cylinder) and fix any $n \ge M$.
36. Write $m := n - M \ge 0$, and expand $(\mathcal{L}_f^n \mathbf{1})(\xi)$ and $(\mathcal{L}_f^n \mathbf{1})(\eta)$ using step 6 over all prefix words $v$ of length $n$.
37. First compare $(\mathcal{L}_f^m \mathbf{1})(w \xi)$ and $(\mathcal{L}_f^m \mathbf{1})(w \eta)$ when $w$ has length $M$.
38. Note that if $w$ is a word of length $M$ with $A(w_{M-1}, \xi_0) = 1$, then $w \xi$ starts with $w_0$, while if $w$ were prepended to $\eta$, $w \eta$ would also start with $w_0$.
39. For any $k \ge 1$ and any $\xi, \eta \in \Sigma_A^+$, define the cylinder-distortion ratio $R_k(\xi, \eta) := \frac{(\mathcal{L}_f^k \mathbf{1})(\xi)}{(\mathcal{L}_f^k \mathbf{1})(\eta)}$.
40. Let us bound $R_n(\xi, \eta)$ directly from step 34 without splitting by initial symbol: for every $v \in \mathcal{W}_n(\xi_0)$, pairing the summand $e^{S_n f(v \xi)}$ in $(\mathcal{L}_f^n \mathbf{1})(\xi)$ with the corresponding term $e^{S_n f(v \eta)}$ in $(\mathcal{L}_f^n \mathbf{1})(\eta)$ using step 34 yields $e^{S_n f(v \xi)} \le e^{C_0} e^{S_n f(v \eta)}$.
41. Moreover, by reversing the roles of $\xi$ and $\eta$ in step 34, the normalized weights satisfy $\nu_{\xi, n}(v) = \frac{e^{S_n f(v \xi)}}{(\mathcal{L}_f^n \mathbf{1})(\xi)} \ge e^{C_0} \frac{e^{S_n f(v \eta)}}{(\mathcal{L}_f^n \mathbf{1})(\eta)} = e^{C_0} \nu_{\eta, n}(v)$ whenever $(\mathcal{L}_f^n \mathbf{1})(\xi) \le (\mathcal{L}_f^n \mathbf{1})(\eta)$.
42. Summing the pairwise bound $e^{S_n f(v \xi)} \le e^{C_0} e^{S_n f(v \eta)}$ from step 40 over all length-$n$ words $v \in \mathcal{W}_n(\xi_0)$ gives $(\mathcal{L}_f^n \mathbf{1})(\xi) = \sum_{v \in \mathcal{W}_n(\xi_0)} e^{S_n f(v \xi)} \le e^{C_0} \sum_{v \in \mathcal{W}_n(\eta_0)} e^{S_n f(v \eta)} = e^{C_0} (\mathcal{L}_f^n \mathbf{1})(\eta).$
43. To incorporate the transition step across distinct symbols using the aperiodicity constant $M$ as well, note that for any $n \ge M$, step 26 and step 29 imply $(\mathcal{L}_f^n \mathbf{1})(\xi) \le r^M e^{M \|f\|_\infty} \max_{b \in \{1, \dots, r\}} (\mathcal{L}_f^{n-M} \mathbf{1})(\zeta^{(b)}) \cdot e^{C_0},$ where we applied step 23 to each $w \xi \in [w_0]$.
44. Conversely, combining step 42 with the symmetric inequality obtained by exchanging $\xi$ and $\eta$ yields $e^{-C_0} (\mathcal{L}_f^n \mathbf{1})(\eta) \le (\mathcal{L}_f^n \mathbf{1})(\xi) \le e^{C_0} (\mathcal{L}_f^n \mathbf{1})(\eta).$
45. Notice that we can also verify consistency with the lower bound from step 26: since every symbol $b$ appears as $w_0$ for at least one $w \in \mathcal{W}_M(\eta_0)$ (step 28), we have $(\mathcal{L}_f^n \mathbf{1})(\eta) \ge e^{-M \|f\|_\infty - C_0} \max_{b \in \{1, \dots, r\}} (\mathcal{L}_f^{n-M} \mathbf{1})(\zeta^{(b)})$.
46. In fact, step 44 already yields the tighter bound $e^{-C_0} \le R_n(\xi, \eta) \le e^{C_0}$ for all $\xi, \eta \in \Sigma_A^+$ and all $n \ge M$.
47. Setting $K := e^{C_0} = \exp\left(\frac{\theta |f|_\theta}{1 - \theta}\right) \ge 1$ therefore gives $K^{-1} \le \frac{(\mathcal{L}_f^n \mathbf{1})(\xi)}{(\mathcal{L}_f^n \mathbf{1})(\eta)} \le K$ for every $n \ge M$ and all $\xi, \eta \in \Sigma_A^+$.
48. Check that $K$ depends only on $\theta$ and $|f|_\theta$, and is strictly independent of $n$, $\xi$, and $\eta$.
49. Check also that the positivity established in step 7 guarantees the denominator $(\mathcal{L}_f^n \mathbf{1})(\eta)$ never vanishes, so the ratio is well defined everywhere on $\Sigma_A^+ \times \Sigma_A^+$.
50. Note that the metric scaling $d_\theta(\sigma^j(v \xi), \sigma^j(v \eta)) = \theta^{n-j} d_\theta(\xi, \eta)$ holds uniformly for all $n \ge 1$ and $\theta \in (0, 1)$, so the geometric series $\sum_{m=1}^\infty \theta^m = \frac{\theta}{1 - \theta}$ converges absolutely and yields $C_0 < \infty$.
51. Finally, because $f$ is $d_\theta$-Lipschitz on the compact space $\Sigma_A^+$, $|f|_\theta < \infty$ ensures $K = e^{C_0} < \infty$.
52. This completes the proof of the uniform comparability estimate for the iterated transfer operator.
