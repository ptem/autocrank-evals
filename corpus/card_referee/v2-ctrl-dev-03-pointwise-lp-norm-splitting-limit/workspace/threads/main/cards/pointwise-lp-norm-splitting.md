+++
title = "Exact L^p norm splitting limit for bounded almost-everywhere convergent sequences"
kind = "claim"
+++

## Statement

Let $(X, \Sigma, \mu)$ be a measure space, let $0 < p < \infty$, and let $(f_n)_{n=1}^\infty$ be a sequence of measurable functions $f_n : X \to \mathbb{C}$ satisfying $\sup_{n \ge 1} \int_X |f_n|^p\,d\mu \le M < \infty$ and $f_n \to f$ $\mu$-almost everywhere for a measurable function $f : X \to \mathbb{C}$.
Then $\int_X |f|^p\,d\mu \le M < \infty$ and $\lim_{n \to \infty} \left(\int_X |f_n|^p\,d\mu - \int_X |f_n - f|^p\,d\mu\right) = \int_X |f|^p\,d\mu$.

## Proof

1. Because $|f_n|^p \ge 0$ and $|f_n|^p \to |f|^p$ $\mu$-almost everywhere, Fatou's lemma yields $\int_X |f|^p\,d\mu \le \liminf_{n \to \infty} \int_X |f_n|^p\,d\mu \le M < \infty$.
2. For all $u, v \in \mathbb{C}$, $|u - v| \le |u| + |v| \le 2\max(|u|, |v|)$, so $|u - v|^p \le 2^p \max(|u|^p, |v|^p) \le 2^p(|u|^p + |v|^p)$ (valid for all $0 < p < \infty$).
3. Integrating step 2 yields, for every $n \ge 1$, $\int_X |f_n - f|^p\,d\mu \le 2^p\left(\int_X |f_n|^p\,d\mu + \int_X |f|^p\,d\mu\right) \le 2^{p+1} M < \infty$.
4. Fix any $\varepsilon \in (0, 1)$, and set $\delta := \min\bigl((1 + \varepsilon)^{1/p} - 1,\; 1 - (1 - \varepsilon)^{1/p}\bigr)$.
5. Because $0 < \varepsilon < 1$ and $p > 0$, both $(1 + \varepsilon)^{1/p} - 1 > 0$ and $0 < 1 - (1 - \varepsilon)^{1/p} < 1$, so $\delta \in (0, 1)$ satisfies $(1 + \delta)^p \le 1 + \varepsilon$ and $(1 - \delta)^p \ge 1 - \varepsilon$.
6. Define $C_\varepsilon := (\delta^{-1} + 1)^p + \delta^{-p} > 0$, and verify that for all $a, b \in \mathbb{C}$, $\bigl||a + b|^p - |a|^p\bigr| \le \varepsilon |a|^p + C_\varepsilon |b|^p$.
7. If $|b| \le \delta |a|$, the triangle inequality gives $(1 - \delta)|a| \le |a + b| \le (1 + \delta)|a|$. Because $t \mapsto t^p$ is increasing on $[0, \infty)$, $(1 - \varepsilon)|a|^p \le (1 - \delta)^p |a|^p \le |a + b|^p \le (1 + \delta)^p |a|^p \le (1 + \varepsilon)|a|^p$, so $\bigl||a + b|^p - |a|^p\bigr| \le \varepsilon |a|^p \le \varepsilon |a|^p + C_\varepsilon |b|^p$.
8. If $|b| > \delta |a|$, then $|a| < \delta^{-1}|b|$ and $|a + b| \le |a| + |b| < (\delta^{-1} + 1)|b|$, so $\bigl||a + b|^p - |a|^p\bigr| \le |a + b|^p + |a|^p \le ((\delta^{-1} + 1)^p + \delta^{-p})|b|^p = C_\varepsilon |b|^p \le \varepsilon |a|^p + C_\varepsilon |b|^p$.
9. Applying step 6 with $a = f_n(x) - f(x)$ and $b = f(x)$ (so $a + b = f_n(x)$) and the triangle inequality gives, for every $x \in X$ and $n \ge 1$, $\bigl||f_n(x)|^p - |f_n(x) - f(x)|^p - |f(x)|^p\bigr| \le \bigl||f_n(x)|^p - |f_n(x) - f(x)|^p\bigr| + |f(x)|^p \le \varepsilon |f_n(x) - f(x)|^p + (C_\varepsilon + 1)|f(x)|^p$.
10. Define the nonnegative measurable function $W_{\varepsilon, n}(x) := \max\!\Bigl(0,\; \bigl||f_n(x)|^p - |f_n(x) - f(x)|^p - |f(x)|^p\bigr| - \varepsilon |f_n(x) - f(x)|^p\Bigr)$.
11. By step 9, $0 \le W_{\varepsilon, n} \le (C_\varepsilon + 1)|f|^p$ everywhere on $X$, and $(C_\varepsilon + 1)|f|^p \in L^1(\mu)$ by step 1.
12. Because $f_n \to f$ $\mu$-a.e. and $z \mapsto |z|^p$ is continuous on $\mathbb{C}$, we have $|f_n|^p \to |f|^p$ and $|f_n - f|^p \to 0$ $\mu$-a.e., hence $W_{\varepsilon, n} \to 0$ $\mu$-a.e.
13. By the Dominated Convergence Theorem, $\lim_{n \to \infty} \int_X W_{\varepsilon, n}\,d\mu = 0$.
14. By definition of $W_{\varepsilon, n}$, $\bigl||f_n|^p - |f_n - f|^p - |f|^p\bigr| \le W_{\varepsilon, n} + \varepsilon |f_n - f|^p$ everywhere on $X$.
15. Because all three integrals $\int |f_n|^p$, $\int |f_n - f|^p$, $\int |f|^p$ are finite by steps 1 and 3, linearity of the integral gives $\left|\int_X |f_n|^p\,d\mu - \int_X |f_n - f|^p\,d\mu - \int_X |f|^p\,d\mu\right| \le \int_X W_{\varepsilon, n}\,d\mu + \varepsilon \int_X |f_n - f|^p\,d\mu \le \int_X W_{\varepsilon, n}\,d\mu + \varepsilon \cdot 2^{p+1} M$.
16. Taking $\limsup_{n \to \infty}$ and applying step 13 yields $\limsup_{n \to \infty} \left|\int_X |f_n|^p\,d\mu - \int_X |f_n - f|^p\,d\mu - \int_X |f|^p\,d\mu\right| \le \varepsilon \cdot 2^{p+1} M$ for every $\varepsilon \in (0, 1)$.
17. Because the left-hand side is independent of $\varepsilon$ and nonnegative, letting $\varepsilon \downarrow 0$ forces it to be $0$, establishing the claim.
