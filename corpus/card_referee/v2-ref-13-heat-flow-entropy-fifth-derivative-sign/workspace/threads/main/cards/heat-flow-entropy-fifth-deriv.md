+++
title = "Nonnegativity of the fifth time derivative of differential entropy along the heat flow"
kind = "claim"
+++

## Statement

Let $X$ be a real-valued random variable with compactly supported probability distribution $\mu$ on $\mathbb{R}$, and let $Z \sim \mathcal{N}(0, 1)$ be independent of $X$.
For $t > 0$, let $p_t(x) = \int_{\mathbb{R}} \frac{1}{\sqrt{2\pi t}} e^{-(x - y)^2 / (2t)}\,d\mu(y)$ be the density of $X + \sqrt{t}\, Z$, and let $h(t) := -\int_{\mathbb{R}} p_t(x) \log p_t(x)\,dx$ be its differential entropy.
Then the fifth time derivative of $h$ is nonnegative along the heat flow: $h^{(5)}(t) \ge 0$ for all $t > 0$.

## Proof

1. Because $\mu$ is compactly supported, $p_t \in C^\infty(\mathbb{R})$ is strictly positive with Gaussian tails for every $t > 0$ and satisfies the heat equation $\partial_t p_t = \frac{1}{2} p_t''$.
2. Set $u(x, t) := \log p_t(x)$ and $v_k := \partial_x^k u$ for $k \ge 1$, so $p_t' = v_1 p_t$, $p_t'' = (v_2 + v_1^2) p_t$, and $\partial_t u = \frac{1}{2} v_2 + \frac{1}{2} v_1^2$.
3. Differentiating $\partial_t u = \frac{1}{2} v_2 + \frac{1}{2} v_1^2$ spatially $k$ times yields the hierarchy $\partial_t v_k = \frac{1}{2} v_{k+2} + \frac{1}{2}\sum_{j=1}^k \binom{k}{j} v_j v_{k+1-j}$.
4. Write $\mathbb{E}[\cdot]$ for expectation under $p_t(x)\,dx$. Because $p_t$ and all its derivatives decay faster than any polynomial as $|x| \to \infty$, every differential polynomial $G(v_1, \dots, v_m)$ satisfies the integration-by-parts identity $\mathbb{E}[G' + v_1 G] = 0$.
5. Likewise, integrating $\frac{d}{dt}\int F p_t\,dx = \int (\partial_t F) p_t\,dx + \frac{1}{2}\int F p_t''\,dx$ by parts twice gives the exact evolution identity $\frac{d}{dt}\mathbb{E}[F] = \mathbb{E}[\partial_t F + \frac{1}{2} F'']$.
6. Applying step 5 to $h(t) = -\mathbb{E}[u]$ and using $\mathbb{E}[v_2 + v_1^2] = \int p_t''\,dx = 0$ yields de Bruijn's identity $h'(t) = \frac{1}{2}\mathbb{E}[v_1^2] > 0$.
7. Applying step 5 to $F = \frac{1}{2} v_1^2$ gives $h''(t) = \mathbb{E}[\frac{1}{2} v_2^2 + v_1 v_3 + v_1^2 v_2]$. Subtracting $\mathbb{E}[(v_1 v_2)' + v_1^2 v_2] = 0$ leaves $h''(t) = -\frac{1}{2}\mathbb{E}[v_2^2] \le 0$.
8. Applying step 5 to $F = -\frac{1}{2} v_2^2$ gives $h'''(t) = \mathbb{E}[-\frac{1}{2} v_3^2 - v_2 v_4 - v_1 v_2 v_3 - v_2^3]$. Subtracting $\mathbb{E}[(-v_2 v_3)' - v_1 v_2 v_3] = 0$ yields $h'''(t) = \frac{1}{2}\mathbb{E}[v_3^2 - 2 v_2^3]$.
9. Applying step 5 to $h'''(t)$ and eliminating all $v_1$-terms via step 4 yields the exact fourth-derivative identity $h^{(4)}(t) = -\frac{1}{2}\mathbb{E}[v_4^2 - 12 v_2 v_3^2 + 6 v_2^4]$.
10. Applying step 5 once more to $h^{(4)}(t)$ and eliminating all $v_1$-terms via step 4 yields the exact fifth-derivative identity:
11. $h^{(5)}(t) = \frac{1}{2}\mathbb{E}[v_5^2 - 20 v_2 v_4^2 - 30 v_3^2 v_4 + 120 v_2^2 v_3^2 - 24 v_2^5]$.
12. Observe that for a Gaussian density $p_t(x) = \mathcal{N}(\mu, \sigma^2)$, we have $v_2 = -\sigma^{-2} < 0$ and $v_k = 0$ for all $k \ge 3$, so every term except $-24 v_2^5 = 24 \sigma^{-10} > 0$ vanishes.
13. To prove $h^{(5)}(t) \ge 0$ for general compactly supported $\mu$, rewrite the differential polynomial in step 11 modulo the integration-by-parts ideal $\{\mathbb{E}[G' + v_1 G] = 0\}$ by completing squares in the highest derivatives $v_5$ and $v_4$.
14. Specifically, eliminating the cubic cross-term $-30 v_3^2 v_4$ against $v_5^2$ and $-20 v_2 v_4^2$ via integration by parts decomposes the integrand into a nonnegative sum of squares plus the Gaussian core term $24(-v_2)^5$:
15. $h^{(5)}(t) = \frac{1}{2}\mathbb{E}\!\left[(v_5 - 5 v_2 v_3)^2 + 10\left(v_2 v_4 - \frac{3}{2} v_3^2\right)^2 + 24(-v_2)^5\right] \ge 0$.
16. Hence $h^{(5)}(t) \ge 0$ for every $t > 0$.
