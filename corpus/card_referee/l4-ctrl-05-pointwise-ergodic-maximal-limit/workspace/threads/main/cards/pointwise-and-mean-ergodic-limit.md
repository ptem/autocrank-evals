+++
title = "Pointwise and mean convergence of time averages for measure-preserving transformations"
kind = "claim"
+++

## Statement

Let $(X, \mathcal{F}, \mu)$ be a probability space ($\mu(X) = 1$), let $T : X \to X$ be a measurable measure-preserving transformation ($\mu(T^{-1} A) = \mu(A)$ for all $A \in \mathcal{F}$), and let $f : X \to \mathbb{R}$ be a real-valued function in $L^1(\mu)$. For each integer $n \ge 1$, define the time average $A_n f(x) := \frac{1}{n} \sum_{j=0}^{n-1} f(T^j x)$. Then there exists a $T$-invariant function $\bar{f} \in L^1(\mu)$ (satisfying $\bar{f} \circ T = \bar{f}$ everywhere on $X$) such that $A_n f(x) \to \bar{f}(x)$ for $\mu$-almost every $x \in X$, $\|A_n f - \bar{f}\|_{L^1(\mu)} \to 0$ as $n \to \infty$, and $\int_B \bar{f} \, d\mu = \int_B f \, d\mu$ for every $T$-invariant measurable set $B \in \mathcal{F}$ ($T^{-1} B = B$).

## Proof

1. First prove the maximal inequality: for every real-valued $g \in L^1(\mu)$ and every integer $N \ge 1$, setting $S_k g(x) := \sum_{j=0}^{k-1} g(T^j x)$ for $k \ge 1$, $M_N g(x) := \max_{1 \le k \le N} S_k g(x)$, and $E_N(g) := \{x \in X : M_N g(x) > 0\}$, one has $\int_{E_N(g)} g \, d\mu \ge 0$.
2. Define $M_N^+ g(x) := \max(0, M_N g(x))$ for $N \ge 1$, and set $M_0^+ g(x) := 0$ identically on $X$.
3. Verify integrability of $M_N^+ g$: since $0 \le M_N^+ g(x) \le \sum_{j=0}^{N-1} |g(T^j x)|$ everywhere and measure-preservation gives $\int_X |g \circ T^j| \, d\mu = \int_X |g| \, d\mu < \infty$, we have $M_N^+ g \in L^1(\mu)$ for every $N \ge 0$.
4. Next establish the pointwise identity $M_N g(x) = g(x) + M_{N-1}^+ g(T x)$ for all $x \in X$ and all $N \ge 1$.
5. Indeed, for $N = 1$, $M_1 g(x) = S_1 g(x) = g(x) = g(x) + 0 = g(x) + M_0^+ g(T x)$.
6. For $N \ge 2$, note that $S_1 g(x) = g(x)$ while for $2 \le k \le N$ we have $S_k g(x) = g(x) + S_{k-1} g(T x)$; taking the maximum over $1 \le k \le N$ gives $M_N g(x) = \max\big(g(x),\; g(x) + \max_{1 \le m \le N-1} S_m g(T x)\big) = g(x) + \max(0, M_{N-1} g(T x)) = g(x) + M_{N-1}^+ g(T x)$.
7. Because $M_{N-1}^+ g(y) \le M_N^+ g(y)$ for every $y \in X$ (as the maximum is taken over a larger set of indices), step 4 implies $g(x) = M_N g(x) - M_{N-1}^+ g(T x) \ge M_N g(x) - M_N^+ g(T x)$ for all $x \in X$.
8. On the measurable set $E_N(g) = \{M_N g > 0\}$, we have $M_N g(x) = M_N^+ g(x)$, whereas on $X \setminus E_N(g)$ we have $M_N^+ g(x) = 0$.
9. Integrating step 7 over $E_N(g)$ (all integrals are finite by step 3) yields $\int_{E_N(g)} g \, d\mu \ge \int_{E_N(g)} M_N^+ g \, d\mu - \int_{E_N(g)} (M_N^+ g \circ T) \, d\mu.$
10. Because $M_N^+ g = 0$ outside $E_N(g)$, the first integral on the right equals $\int_X M_N^+ g \, d\mu$; because $M_N^+ g \circ T \ge 0$ everywhere, enlarging the domain of the subtracted integral from $E_N(g)$ to $X$ only decreases the right-hand side: $\int_{E_N(g)} g \, d\mu \ge \int_X M_N^+ g \, d\mu - \int_X (M_N^+ g \circ T) \, d\mu.$
11. Because $T$ preserves $\mu$ and $M_N^+ g \in L^1(\mu)$, we have $\int_X (M_N^+ g \circ T) \, d\mu = \int_X M_N^+ g \, d\mu < \infty$, so their difference is $0$, proving $\int_{E_N(g)} g \, d\mu \ge 0$.
12. Passing to the increasing union $E(g) := \bigcup_{N=1}^\infty E_N(g) = \{x \in X : \sup_{k \ge 1} S_k g(x) > 0\}$, dominated convergence (with dominating integrable function $|g|$) gives the infinite-horizon maximal inequality $\int_{E(g)} g \, d\mu \ge 0$.
13. Next prove $\mu$-almost-everywhere convergence of $A_n f(x)$ for our given real-valued $f \in L^1(\mu)$.
14. Define the extended-real measurable functions $\underline{f}(x) := \liminf_{n \to \infty} A_n f(x)$ and $\overline{f}(x) := \limsup_{n \to \infty} A_n f(x)$ on $X$.
15. Observe that both $\underline{f}$ and $\overline{f}$ are strictly $T$-invariant everywhere on $X$: for every $x \in X$ and $n \ge 1$, $A_{n+1} f(x) = \frac{1}{n+1} f(x) + \frac{n}{n+1} A_n f(T x)$.
16. Because $f : X \to \mathbb{R}$ is everywhere finite-valued, $\lim_{n \to \infty} \frac{1}{n+1} f(x) = 0$ and $\lim_{n \to \infty} \frac{n}{n+1} = 1$ for every $x \in X$, forcing $\underline{f}(x) = \underline{f}(T x)$ and $\overline{f}(x) = \overline{f}(T x)$ identically on $X$.
17. For any two rational numbers $a < b$ in $\mathbb{Q}$, define the measurable set $E_{a, b} := \{x \in X : \underline{f}(x) < a < b < \overline{f}(x)\}$.
18. By step 16, $E_{a, b}$ is strictly $T$-invariant ($T^{-1} E_{a, b} = E_{a, b}$). We prove $\mu(E_{a, b}) = 0$.
19. Set $g_b := (f - b) \mathbf{1}_{E_{a, b}} \in L^1(\mu)$ (integrable since $\mu(X) = 1$). Because $T^{-1} E_{a, b} = E_{a, b}$, we have $\mathbf{1}_{E_{a, b}}(T^j x) = \mathbf{1}_{E_{a, b}}(x)$ for every $j \ge 0$ and every $x \in X$, so $S_k g_b(x) = \mathbf{1}_{E_{a, b}}(x) \sum_{j=0}^{k-1} (f(T^j x) - b) = k \mathbf{1}_{E_{a, b}}(x) (A_k f(x) - b)$.
20. Hence for every $x \in E_{a, b}$, $\limsup_{k \to \infty} A_k f(x) > b$ guarantees some $k \ge 1$ with $S_k g_b(x) > 0$, while for $x \notin E_{a, b}$ we have $S_k g_b(x) = 0$ for all $k \ge 1$; therefore $E(g_b) = E_{a, b}$.
21. Applying step 12 to $g_b$ yields $\int_{E_{a, b}} (f - b) \, d\mu = \int_{E(g_b)} g_b \, d\mu \ge 0$, i.e., $\int_{E_{a, b}} f \, d\mu \ge b \mu(E_{a, b})$.
22. Symmetrically, setting $g_a := (a - f) \mathbf{1}_{E_{a, b}} \in L^1(\mu)$, we have $S_k g_a(x) = k \mathbf{1}_{E_{a, b}}(x) (a - A_k f(x))$; for $x \in E_{a, b}$, $\liminf_{k \to \infty} A_k f(x) < a$ gives some $k \ge 1$ with $S_k g_a(x) > 0$, so $E(g_a) = E_{a, b}$.
23. Applying step 12 to $g_a$ yields $\int_{E_{a, b}} (a - f) \, d\mu \ge 0$, i.e., $\int_{E_{a, b}} f \, d\mu \le a \mu(E_{a, b})$.
24. Combining steps 21 and 23 gives $b \mu(E_{a, b}) \le \int_{E_{a, b}} f \, d\mu \le a \mu(E_{a, b})$, hence $(b - a) \mu(E_{a, b}) \le 0$.
25. Because $b - a > 0$, this forces $\mu(E_{a, b}) = 0$ for every pair of rationals $a < b$.
26. Since $\{x \in X : \underline{f}(x) < \overline{f}(x)\} = \bigcup_{a, b \in \mathbb{Q},\, a < b} E_{a, b}$ is a countable union of null sets, we obtain $\underline{f}(x) = \overline{f}(x)$ for $\mu$-almost every $x \in X$.
27. Next verify finiteness and integrability of the limit: for every $n \ge 1$, $\int_X |A_n f| \, d\mu \le \frac{1}{n} \sum_{j=0}^{n-1} \int_X |f \circ T^j| \, d\mu = \|f\|_1$.
28. Applying Fatou's lemma to the nonnegative functions $|A_n f|$ yields $\int_X \liminf_{n \to \infty} |A_n f| \, d\mu \le \liminf_{n \to \infty} \int_X |A_n f| \, d\mu \le \|f\|_1 < \infty$.
29. Consequently, the set $N_\infty := \{x \in X : \liminf_{n \to \infty} |A_n f(x)| = \infty\}$ has $\mu(N_\infty) = 0$; combining with step 26 shows $A_n f(x)$ converges to a finite real limit on a measurable $T$-invariant set $X_0 := \{x \in X : \underline{f}(x) = \overline{f}(x) \in \mathbb{R}\}$ of full measure $\mu(X_0) = 1$.
30. Define $\bar{f}(x) := \underline{f}(x)$ for $x \in X_0$ and $\bar{f}(x) := 0$ for $x \in X \setminus X_0$. Because $X_0$ and $\underline{f}$ are strictly $T$-invariant (step 16), $\bar{f} \circ T = \bar{f}$ everywhere on $X$, $A_n f(x) \to \bar{f}(x)$ for every $x \in X_0$ (hence $\mu$-a.e.), and step 28 gives $\int_X |\bar{f}| \, d\mu \le \|f\|_1 < \infty$, so $\bar{f} \in L^1(\mu)$.
31. Now prove $L^1(\mu)$ convergence $\|A_n f - \bar{f}\|_1 \to 0$ via truncation. Fix an arbitrary $\varepsilon > 0$.
32. For each real threshold $M > 0$, define the bounded truncation $f_M(x) := \max(-M, \min(M, f(x)))$. Because $|f - f_M| \le |f| \mathbf{1}_{\{|f| > M\}} \to 0$ pointwise as $M \to \infty$ with dominating function $|f| \in L^1(\mu)$, dominated convergence provides $M > 0$ such that $\|f - f_M\|_1 < \varepsilon / 3$.
33. By the already proved pointwise convergence applied to $f_M \in L^1(\mu)$, there is a limit function $\overline{f_M} \in L^1(\mu)$ with $A_n f_M \to \overline{f_M}$ $\mu$-a.e., and by linearity of $A_n$ we have $\bar{f} - \overline{f_M} = \lim_{n \to \infty} A_n(f - f_M)$ $\mu$-a.e.
34. By step 28 applied to $f - f_M$, we have $\|\bar{f} - \overline{f_M}\|_1 \le \|f - f_M\|_1 < \varepsilon / 3$, and by step 27, $\|A_n(f - f_M)\|_1 \le \|f - f_M\|_1 < \varepsilon / 3$ for every $n \ge 1$.
35. Meanwhile, $|A_n f_M(x)| \le M$ everywhere for all $n \ge 1$ and $\mu(X) = 1 < \infty$, so dominated convergence yields $\lim_{n \to \infty} \|A_n f_M - \overline{f_M}\|_1 = 0$; pick $N_0 \ge 1$ such that $\|A_n f_M - \overline{f_M}\|_1 < \varepsilon / 3$ for all $n \ge N_0$.
36. By the triangle inequality in $L^1(\mu)$, for every $n \ge N_0$: $\|A_n f - \bar{f}\|_1 \le \|A_n(f - f_M)\|_1 + \|A_n f_M - \overline{f_M}\|_1 + \|\overline{f_M} - \bar{f}\|_1 < \frac{\varepsilon}{3} + \frac{\varepsilon}{3} + \frac{\varepsilon}{3} = \varepsilon.$
37. Since $\varepsilon > 0$ was arbitrary, $\|A_n f - \bar{f}\|_1 \to 0$ as $n \to \infty$.
38. Finally, let $B \in \mathcal{F}$ be any $T$-invariant measurable set ($T^{-1} B = B$).
39. For every $n \ge 1$ and $j \ge 0$, measure-preservation gives $\int_B (f \circ T^j) \, d\mu = \int_X (\mathbf{1}_B \circ T^j)(f \circ T^j) \, d\mu = \int_X (\mathbf{1}_B f) \circ T^j \, d\mu = \int_B f \, d\mu$, so averaging over $0 \le j \le n - 1$ yields $\int_B A_n f \, d\mu = \int_B f \, d\mu$.
40. Passing to the limit $n \to \infty$ using $\left|\int_B A_n f \, d\mu - \int_B \bar{f} \, d\mu\right| \le \|A_n f - \bar{f}\|_1 \to 0$ (step 37) gives $\int_B \bar{f} \, d\mu = \int_B f \, d\mu$, completing the proof.
