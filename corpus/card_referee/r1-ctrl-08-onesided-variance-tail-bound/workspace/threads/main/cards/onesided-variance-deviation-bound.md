+++
title = "One-sided upper tail bound in terms of mean and variance"
kind = "claim"
+++

## Statement

Let $X$ be a real-valued random variable on a probability space $(\Omega, \mathcal{F}, \mathbb{P})$ with finite expectation $\mu := \mathbb{E}[X]$ and finite variance $\sigma^2 := \operatorname{Var}(X) = \mathbb{E}[(X - \mu)^2] < \infty$. Then for every real number $t > 0$, $\mathbb{P}(X - \mu \ge t) \le \frac{\sigma^2}{\sigma^2 + t^2}$.

## Proof

1. Define the centered random variable $Y := X - \mu$.
2. By linearity of expectation, $\mathbb{E}[Y] = \mathbb{E}[X] - \mu = 0$.
3. By definition of variance, $\mathbb{E}[Y^2] = \mathbb{E}[(X - \mu)^2] = \sigma^2 \ge 0$.
4. Fix an arbitrary real number $t > 0$, and let $u \ge 0$ be any nonnegative real parameter.
5. On the event $\{Y \ge t\}$, adding $u$ to both sides yields $Y + u \ge t + u$.
6. Because $t > 0$ and $u \ge 0$, we have $t + u > 0$, so every outcome satisfying $Y + u \ge t + u$ also satisfies $Y + u > 0$.
7. Squaring both sides of the inequality between nonnegative quantities $Y + u \ge t + u > 0$ yields $(Y + u)^2 \ge (t + u)^2$.
8. Hence we have the event inclusion $\{Y \ge t\} \subseteq \{(Y + u)^2 \ge (t + u)^2\}$ (note that outcomes outside $\{Y \ge t\}$ do not affect this inclusion).
9. By monotonicity of probability measures, $\mathbb{P}(Y \ge t) \le \mathbb{P}((Y + u)^2 \ge (t + u)^2)$.
10. Because the random variable $(Y + u)^2$ is everywhere nonnegative and $(t + u)^2 > 0$, applying the nonnegative-variable tail inequality (Markov's inequality) gives $\mathbb{P}((Y + u)^2 \ge (t + u)^2) \le \frac{\mathbb{E}[(Y + u)^2]}{(t + u)^2}$.
11. Expand the expectation in the numerator using linearity and Steps 2 and 3: $\mathbb{E}[(Y + u)^2] = \mathbb{E}[Y^2] + 2u\,\mathbb{E}[Y] + u^2 = \sigma^2 + u^2$.
12. Combining Steps 9 through 11 yields $\mathbb{P}(X - \mu \ge t) \le \frac{\sigma^2 + u^2}{(t + u)^2}$ for every real $u \ge 0$.
13. Now choose the specific nonnegative parameter $u := \frac{\sigma^2}{t} \ge 0$ (which is well defined since $t > 0$ and works both when $\sigma^2 = 0$ and when $\sigma^2 > 0$).
14. Compute the numerator at $u = \sigma^2 / t$: $\sigma^2 + u^2 = \sigma^2 + \frac{\sigma^4}{t^2} = \frac{\sigma^2 (t^2 + \sigma^2)}{t^2}$.
15. Compute the denominator at $u = \sigma^2 / t$: $(t + u)^2 = \left(t + \frac{\sigma^2}{t}\right)^2 = \frac{(t^2 + \sigma^2)^2}{t^2}$.
16. Because $t > 0$ and $\sigma^2 \ge 0$, we have $t^2 + \sigma^2 > 0$, so dividing Step 14 by Step 15 cancels $(t^2 + \sigma^2) / t^2$ cleanly.
17. This yields $\frac{\sigma^2 + u^2}{(t + u)^2} = \frac{\sigma^2}{\sigma^2 + t^2}$, and Step 12 concludes $\mathbb{P}(X - \mu \ge t) \le \frac{\sigma^2}{\sigma^2 + t^2}$.
