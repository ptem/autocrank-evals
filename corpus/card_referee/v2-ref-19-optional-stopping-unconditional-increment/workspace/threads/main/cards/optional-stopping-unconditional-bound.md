+++
title = "Optional stopping under finite expected stopping time and uniform unconditional L^1 increment bound"
kind = "claim"
deps = ["dominated-optional-stopping", "stopped-independent-sum-identity"]
+++

## Statement

Let $(M_n)_{n \ge 0}$ be an $(\mathcal{F}_n)$-martingale and let $\tau$ be an $(\mathcal{F}_n)$-stopping time with $\mathbb{E}[\tau] < \infty$.
If there exists a constant $C < \infty$ such that $\mathbb{E}[|M_{n+1} - M_n|] \le C$ for every $n \ge 0$, then $M_\tau \in L^1$ and $\mathbb{E}[M_\tau] = \mathbb{E}[M_0]$.

## Proof

1. Since $\tau$ takes values in $\mathbb{Z}_{\ge 0} \cup \{\infty\}$ and $\mathbb{E}[\tau] < \infty$, we have $\mathbb{P}(\tau = \infty) = 0$, i.e., $\mathbb{P}(\tau < \infty) = 1$.
2. By the tail-sum formula for nonnegative integer-valued random variables, $\sum_{n=0}^\infty \mathbb{P}(\tau > n) = \sum_{n=0}^\infty \sum_{k=n+1}^\infty \mathbb{P}(\tau = k) = \sum_{k=1}^\infty k\,\mathbb{P}(\tau = k) = \mathbb{E}[\tau] < \infty$.
3. Define the martingale differences $\Delta_n := M_{n+1} - M_n$ for $n \ge 0$, and set $Y_n := |\Delta_n| \ge 0$.
4. Since $(M_n)$ is an $(\mathcal{F}_n)$-martingale, each $M_n$ is integrable and $\mathcal{F}_n$-measurable, so $Y_n$ is integrable and $\mathcal{F}_{n+1}$-measurable with $\mathbb{E}[Y_n] \le C$ by hypothesis.
5. For any integer $k \ge 1$, telescoping the stopped martingale gives $M_{\tau \wedge k} = M_0 + \sum_{n=0}^{(\tau \wedge k) - 1} \Delta_n = M_0 + \sum_{n=0}^{k - 1} \mathbf{1}_{\{\tau > n\}} \Delta_n$.
6. Because $\tau$ is an $(\mathcal{F}_n)$-stopping time, $\{\tau > n\} = \{\tau \le n\}^c \in \mathcal{F}_n$ for every $n \ge 0$.
7. By the martingale property, $\mathbb{E}[\Delta_n \mid \mathcal{F}_n] = \mathbb{E}[M_{n+1} - M_n \mid \mathcal{F}_n] = 0$ almost surely for all $n \ge 0$, so $\mathbb{E}[\mathbf{1}_{\{\tau > n\}} \Delta_n] = 0$ and $\mathbb{E}[M_{\tau \wedge k}] = \mathbb{E}[M_0]$ for every $k \ge 1$.
8. To pass to the limit $k \to \infty$ via `dominated-optional-stopping`, estimate the total variation sum $S := \sum_{n=0}^{\tau - 1} |M_{n+1} - M_n| = \sum_{n=0}^{\tau - 1} Y_n$.
9. Since each $Y_n \ge 0$, $\mathbb{E}[S] = \mathbb{E}\!\left[\sum_{n=0}^\infty \mathbf{1}_{\{\tau > n\}} Y_n\right]$ is well defined in $[0, \infty]$.
10. Because each increment $\Delta_n = M_{n+1} - M_n$ is a future martingale innovation orthogonal to $\mathcal{F}_n$, the event $\{\tau > n\} \in \mathcal{F}_n$ depends only on the history up to time $n$ while $Y_n = |\Delta_n|$ is determined at step $n + 1$.
11. Invoking `stopped-independent-sum-identity` for the stopping time $\tau$ and the integrable nonnegative sequence $(Y_n)_{n \ge 0}$ yields $\mathbb{E}\!\left[\sum_{n=0}^{\tau - 1} Y_n\right] = \sum_{n=0}^\infty \mathbb{P}(\tau > n)\,\mathbb{E}[Y_n]$.
12. Applying the uniform bound $\mathbb{E}[Y_n] = \mathbb{E}[|M_{n+1} - M_n|] \le C$ term by term gives $\mathbb{E}\!\left[\sum_{n=0}^{\tau - 1} |M_{n+1} - M_n|\right] \le C \sum_{n=0}^\infty \mathbb{P}(\tau > n)$.
13. Substituting step 2 gives $\mathbb{E}\!\left[\sum_{n=0}^{\tau - 1} |M_{n+1} - M_n|\right] \le C\,\mathbb{E}[\tau] < \infty$.
14. Thus all hypotheses of `dominated-optional-stopping` are satisfied: $(M_n)$ is an $(\mathcal{F}_n)$-martingale, $\tau$ is an $(\mathcal{F}_n)$-stopping time with $\mathbb{P}(\tau < \infty) = 1$, and $\mathbb{E}[\sum_{n=0}^{\tau - 1} |M_{n+1} - M_n|] < \infty$.
15. Applying `dominated-optional-stopping` yields $M_\tau \in L^1$ and $\mathbb{E}[M_\tau] = \mathbb{E}[M_0]$.
