+++
title = "Conservativeness of the gamma confidence interval for weighted Poisson sums"
kind = "claim"
+++

## Statement

Let $k \ge 1$ be an integer, let $X_1, \dots, X_k$ be independent Poisson random variables with means $\lambda_1, \dots, \lambda_k > 0$, and let $w_1, \dots, w_k > 0$ be fixed weights with $w_{\max} := \max_{1 \le j \le k} w_j$. Set $\mu := \sum_{j=1}^k w_j \lambda_j$, $Y := \sum_{j=1}^k w_j X_j$, and $V := \sum_{j=1}^k w_j^2 X_j$. For $\alpha = 0.05$, define the interval $[L(X), U(X)]$ by $L(X) := 0$ when $Y = 0$, and otherwise
$$L(X) := F_{\mathrm{Gamma}(Y^2/V,\, V/Y)}^{-1}(\alpha/2), \qquad U(X) := F_{\mathrm{Gamma}((Y + w_{\max})^2 / (V + w_{\max}^2),\, (V + w_{\max}^2)/(Y + w_{\max}))}^{-1}(1 - \alpha/2),$$
where $\mathrm{Gamma}(a, \theta)$ denotes the gamma distribution with shape $a > 0$ and scale $\theta > 0$ (and for $Y = 0$, $U(X) := F_{\mathrm{Gamma}(1,\, w_{\max})}^{-1}(1 - \alpha/2)$).
Then the interval is always conservative in both the two-sided and upper one-sided senses:
$$\mathbb{P}\bigl(L(X) \le \mu \le U(X)\bigr) \ge 0.95 \qquad \text{and} \qquad \mathbb{P}\bigl(\mu \le U(X)\bigr) \ge 0.975.$$

## Proof
