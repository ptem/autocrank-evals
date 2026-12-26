+++
title = "Explicit zero-sum and remainder formula for the summatory function of Lambda(n)/n"
kind = "claim"
+++

## Statement

Let $\Lambda(n)$ be the von Mangoldt function, $\psi(x) = \sum_{n \le x} \Lambda(n)$, and $\widetilde{\psi}(x) = \sum_{n \le x} \frac{\Lambda(n)}{n}$ for $x > 1$.
Assume the classical explicit formula (valid for every $t > 1$ that is not a prime power, with symmetric pairing $\rho, \bar{\rho}$ over the nontrivial zeros $\rho$ of $\zeta(s)$): $\psi(t) = t - \sum_{\rho} \frac{t^\rho}{\rho} - \frac{\zeta'(0)}{\zeta(0)} - \frac{1}{2}\log(1 - t^{-2})$, together with $\zeta(0) = -\frac{1}{2}$, $\zeta'(0) = -\frac{1}{2}\log(2\pi)$, the Mertens asymptotic $\lim_{x \to \infty} (\widetilde{\psi}(x) - \log x) = -\gamma$ (where $\gamma$ is the Euler-Mascheroni constant), and $\sum_\rho \frac{1}{|\rho(\rho - 1)|} < \infty$.
Then for all $x > 1$, $\widetilde{\psi}(x) = \log x - \gamma + \frac{\psi(x) - x}{x} - \sum_{\rho} \frac{x^{\rho - 1}}{\rho(\rho - 1)} + \frac{B(x)}{x}$, where $B(x) = -\log(2\pi) + \frac{1}{2}\log(1 - x^{-2}) + \frac{x}{2}\log\frac{x+1}{x-1} - 1$.

## Proof

1. For any $x > 1$, express $\widetilde{\psi}(x)$ in terms of $\psi(t)$ by Stieltjes partial summation:
2. $\int_1^x \frac{\psi(t)}{t^2}\,dt = \sum_{n \le x} \Lambda(n) \int_n^x \frac{dt}{t^2} = \sum_{n \le x} \Lambda(n)\left(\frac{1}{n} - \frac{1}{x}\right) = \widetilde{\psi}(x) - \frac{\psi(x)}{x}$.
3. Rearranging gives the exact identity $\widetilde{\psi}(x) = \frac{\psi(x)}{x} + \int_1^x \frac{\psi(t)}{t^2}\,dt$.
4. Since the set of prime powers has Lebesgue measure zero, we may substitute the explicit formula into the integral $\int_1^x \frac{\psi(t)}{t^2}\,dt$.
5. Evaluate the constant term from the logarithmic derivative at $s = 0$: from $\zeta(0) = -\frac{1}{2}$ and $\zeta'(0) = -\frac{1}{2}\log(2\pi)$, we have $\frac{\zeta'(0)}{\zeta(0)} = -\log(2\pi)$, so $-\frac{\zeta'(0)}{\zeta(0)} = +\log(2\pi)$.
6. Thus, for almost every $t > 1$, $\psi(t) = t - \sum_{\rho} \frac{t^\rho}{\rho} + \log(2\pi) - \frac{1}{2}\log(1 - t^{-2})$.
7. Define $r(t) = -\log(2\pi) + \frac{1}{2}\log(1 - t^{-2})$, so $\psi(t) = t - \sum_\rho \frac{t^\rho}{\rho} - r(t)$ for almost every $t > 1$.
8. Because the partial sums $\sum_{|\operatorname{Im}\rho| \le T} \frac{t^\rho}{\rho}$ converge boundedly on compact subsets of $(1, x]$ and $\sum_\rho \frac{1}{|\rho(\rho-1)|} < \infty$ with $\operatorname{Re}(\rho) \in (0, 1)$, term-by-term integration over $[1, x]$ gives:
9. $\int_1^x \frac{\psi(t)}{t^2}\,dt = \int_1^x \frac{dt}{t} - \sum_{\rho} \frac{1}{\rho} \int_1^x t^{\rho - 2}\,dt - \int_1^x \frac{r(t)}{t^2}\,dt$.
10. Computing the elementary integrals gives $\int_1^x \frac{dt}{t} = \log x$ and $\int_1^x t^{\rho - 2}\,dt = \frac{x^{\rho - 1} - 1}{\rho - 1}$.
11. Observe that $r(t) = O(1)$ as $t \to \infty$ and $r(t) \sim \frac{1}{2}\log(t-1)$ as $t \to 1^+$, so $r(t)/t^2 \in L^1(1, \infty)$.
12. Splitting $\int_1^x \frac{r(t)}{t^2}\,dt = \int_1^\infty \frac{r(t)}{t^2}\,dt - \int_x^\infty \frac{r(t)}{t^2}\,dt$ and writing $\frac{\psi(x)}{x} = 1 + \frac{\psi(x) - x}{x}$, step 3 becomes:
13. $\widetilde{\psi}(x) - \log x = \frac{\psi(x) - x}{x} - \sum_{\rho} \frac{x^{\rho - 1}}{\rho(\rho - 1)} + C_0 + \int_x^\infty \frac{r(t)}{t^2}\,dt$,
14. where $C_0 = 1 + \sum_{\rho} \frac{1}{\rho(\rho - 1)} - \int_1^\infty \frac{r(t)}{t^2}\,dt$ is a constant independent of $x$.
15. Let $x \to \infty$ in step 13. By the Prime Number Theorem, $\frac{\psi(x) - x}{x} \to 0$.
16. Since $\operatorname{Re}(\rho) < 1$ for every nontrivial zero and $\sum_\rho \frac{1}{|\rho(\rho-1)|} < \infty$, dominated convergence implies $\sum_\rho \frac{x^{\rho - 1}}{\rho(\rho - 1)} \to 0$ as $x \to \infty$.
17. Likewise $\int_x^\infty \frac{r(t)}{t^2}\,dt \to 0$ as $x \to \infty$ because $r(t)/t^2 \in L^1(1, \infty)$.
18. Comparing step 13 as $x \to \infty$ with the Mertens asymptotic $\lim_{x \to \infty} (\widetilde{\psi}(x) - \log x) = -\gamma$ forces $C_0 = -\gamma$.
19. It remains to evaluate the tail integral $I(x) = \int_x^\infty \frac{r(t)}{t^2}\,dt$ in closed form.
20. Substituting $u = 1/t$ ($du = -dt/t^2$) gives $I(x) = \int_0^{1/x} \left(-\log(2\pi) + \frac{1}{2}\log(1 - u^2)\right)\,du = -\frac{\log(2\pi)}{x} + \frac{1}{2}\int_0^{1/x} [\log(1 - u) + \log(1 + u)]\,du$.
21. Using the antiderivatives $\int \log(1 \pm u)\,du = \pm(1 \pm u)\log(1 \pm u) - u$, we obtain for $a = 1/x \in (0, 1)$:
22. $\int_0^a \log(1 - u)\,du = -(1 - a)\log(1 - a) - a$ and $\int_0^a \log(1 + u)\,du = (1 + a)\log(1 + a) - a$.
23. Adding these two integrals yields $\int_0^a \log(1 - u^2)\,du = \log\frac{1 + a}{1 - a} + a \log(1 - a^2) - 2a$.
24. Multiplying by $\frac{1}{2}$ and substituting $a = 1/x$ gives $\frac{1}{2}\int_0^{1/x} \log(1 - u^2)\,du = \frac{1}{2}\log\frac{x + 1}{x - 1} + \frac{1}{2x}\log(1 - x^{-2}) - \frac{1}{x}$.
25. Combining steps 20 and 24 yields $I(x) = \frac{B(x)}{x}$, where $B(x) = -\log(2\pi) + \frac{1}{2}\log(1 - x^{-2}) + \frac{x}{2}\log\frac{x+1}{x-1} - 1$.
26. Substituting $C_0 = -\gamma$ and $I(x) = B(x)/x$ into step 13 completes the proof.
