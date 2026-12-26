+++
title = "Sublinear regret bound for exponentially preconditioned online gradient descent"
kind = "claim"
+++

## Statement

Let $\mathcal{X} \subset \mathbb{R}^d$ be a nonempty compact convex set with $\ell_\infty$-diameter $D_\infty = \sup_{x, y \in \mathcal{X}} \|x - y\|_\infty < \infty$, and let $f_1, \dots, f_T : \mathcal{X} \to \mathbb{R}$ be convex differentiable functions with uniformly bounded gradients $\|g_t\|_\infty \le G_\infty$, where $g_t = \nabla f_t(x_t)$.
Fix parameters $\beta_1 \in [0, 1)$, $\beta_2 \in (0, 1)$ satisfying $\beta_1 < \sqrt{\beta_2}$, $\lambda \in (0, 1)$, and $\alpha > 0$. Define $\beta_{1,t} = \beta_1 \lambda^{t-1}$, $\alpha_t = \alpha / \sqrt{t}$, $m_0 = v_0 = 0 \in \mathbb{R}^d$, and the componentwise iteration (assuming $v_{t,i} > 0$ for $t \ge 1$, with $V_t = \operatorname{diag}(v_t)$ and weighted projection $\Pi_{\mathcal{X}, V_t^{1/2}}(z) = \arg\min_{x \in \mathcal{X}} \sum_{i=1}^d v_{t,i}^{1/2}(x_i - z_i)^2$):
$m_t = \beta_{1,t} m_{t-1} + (1 - \beta_{1,t}) g_t$, $v_t = \beta_2 v_{t-1} + (1 - \beta_2) g_t^2$, and $x_{t+1} = \Pi_{\mathcal{X}, V_t^{1/2}}(x_t - \alpha_t V_t^{-1/2} m_t)$.
Then for any $x^* \in \mathcal{X}$, the cumulative regret $R(T) = \sum_{t=1}^T (f_t(x_t) - f_t(x^*))$ satisfies $R(T) = O(\sqrt{T})$ as $T \to \infty$.

## Proof

1. By convexity of each $f_t$, we have $f_t(x_t) - f_t(x^*) \le \langle g_t, x_t - x^* \rangle = \sum_{i=1}^d g_{t,i} (x_{t,i} - x^*_i)$.
2. For each $t \ge 1$, non-expansiveness of the weighted Euclidean projection $\Pi_{\mathcal{X}, V_t^{1/2}}$ onto the convex set $\mathcal{X}$ gives $\|V_t^{1/4}(x_{t+1} - x^*)\|_2^2 \le \|V_t^{1/4}(x_t - \alpha_t V_t^{-1/2} m_t - x^*)\|_2^2$.
3. Expanding the right-hand side coordinatewise yields $\sum_{i=1}^d v_{t,i}^{1/2} (x_{t+1,i} - x^*_i)^2 \le \sum_{i=1}^d v_{t,i}^{1/2} (x_{t,i} - x^*_i)^2 - 2 \alpha_t \sum_{i=1}^d m_{t,i}(x_{t,i} - x^*_i) + \alpha_t^2 \sum_{i=1}^d \frac{m_{t,i}^2}{v_{t,i}^{1/2}}$.
4. Substitute $m_{t,i} = \beta_{1,t} m_{t-1,i} + (1 - \beta_{1,t}) g_{t,i}$ into the linear cross-term and rearrange:
5. $\sum_{i=1}^d g_{t,i}(x_{t,i} - x^*_i) \le \sum_{i=1}^d \left\{ \frac{v_{t,i}^{1/2}}{2\alpha_t (1 - \beta_{1,t})}\bigl[(x_{t,i} - x^*_i)^2 - (x_{t+1,i} - x^*_i)^2\bigr] + \frac{\alpha_t}{2(1 - \beta_{1,t})} \frac{m_{t,i}^2}{v_{t,i}^{1/2}} - \frac{\beta_{1,t}}{1 - \beta_{1,t}} m_{t-1,i}(x_{t,i} - x^*_i) \right\}$.
6. For $t \ge 2$, apply Young's inequality $-m_{t-1,i}(x_{t,i} - x^*_i) \le \frac{\alpha_t}{2 v_{t-1,i}^{1/2}} m_{t-1,i}^2 + \frac{v_{t-1,i}^{1/2}}{2\alpha_t}(x_{t,i} - x^*_i)^2$ (for $t = 1$ this term vanishes since $m_0 = 0$).
7. Since $1 - \beta_{1,t} \ge 1 - \beta_1 > 0$ for every $t \ge 1$, summing over $t = 1, \dots, T$ yields $\sum_{t=1}^T \langle g_t, x_t - x^* \rangle \le S_1 + S_2 + S_3$, where:
8. $S_1 = \frac{1}{2(1-\beta_1)} \sum_{t=1}^T \sum_{i=1}^d \frac{v_{t,i}^{1/2}}{\alpha_t}\bigl[(x_{t,i} - x^*_i)^2 - (x_{t+1,i} - x^*_i)^2\bigr]$,
9. $S_2 = \frac{1}{2(1-\beta_1)} \sum_{t=1}^T \sum_{i=1}^d \alpha_t \frac{m_{t,i}^2}{v_{t,i}^{1/2}} + \frac{1}{2(1-\beta_1)} \sum_{t=2}^T \sum_{i=1}^d \beta_{1,t}\alpha_t \frac{m_{t-1,i}^2}{v_{t-1,i}^{1/2}}$,
10. $S_3 = \frac{1}{2(1-\beta_1)} \sum_{t=2}^T \sum_{i=1}^d \frac{\beta_{1,t} v_{t-1,i}^{1/2}}{\alpha_t} (x_{t,i} - x^*_i)^2$.
11. First bound $S_2$. Unrolling the recursions gives $m_{t,i} = \sum_{k=1}^t (1 - \beta_{1,k})\bigl(\prod_{j=k+1}^t \beta_{1,j}\bigr) g_{k,i}$ and $v_{t,i} = (1 - \beta_2)\sum_{k=1}^t \beta_2^{t-k} g_{k,i}^2$.
12. Since $0 < 1 - \beta_{1,k} \le 1$ and $\beta_{1,j} \le \beta_1$, we have $|m_{t,i}| \le \sum_{k=1}^t \beta_1^{t-k} |g_{k,i}|$, so Cauchy-Schwarz gives $m_{t,i}^2 \le \bigl(\sum_{k=1}^t \beta_1^{t-k}\bigr)\bigl(\sum_{k=1}^t \beta_1^{t-k} g_{k,i}^2\bigr) \le \frac{1}{1 - \beta_1} \sum_{k=1}^t \beta_1^{t-k} g_{k,i}^2$.
13. Because $v_{t,i}^{1/2} \ge \sqrt{1 - \beta_2}\,\beta_2^{(t-k)/2} |g_{k,i}|$ for every $1 \le k \le t$ and $\gamma := \beta_1 / \sqrt{\beta_2} < 1$, we obtain $\frac{m_{t,i}^2}{v_{t,i}^{1/2}} \le \frac{1}{(1 - \beta_1)\sqrt{1 - \beta_2}} \sum_{k=1}^t \gamma^{t-k} |g_{k,i}|$.
14. Multiplying by $\alpha_t = \alpha/\sqrt{t} \le \alpha/\sqrt{k}$ (for $k \le t$), using $|g_{k,i}| \le G_\infty$, and exchanging the order of summation gives:
15. $\sum_{t=1}^T \alpha_t \frac{m_{t,i}^2}{v_{t,i}^{1/2}} \le \frac{\alpha G_\infty}{(1-\beta_1)\sqrt{1-\beta_2}} \sum_{k=1}^T \frac{1}{\sqrt{k}} \sum_{t=k}^T \gamma^{t-k} \le \frac{2\alpha G_\infty \sqrt{T}}{(1-\beta_1)\sqrt{1-\beta_2}(1-\gamma)}$.
16. Since $\beta_{1,t} \le 1$ and $\alpha_t \le \alpha_{t-1}$, the second sum in $S_2$ satisfies the same bound, giving $S_2 = O(\sqrt{T})$.
17. Next bound $S_3$. Using $(x_{t,i} - x^*_i)^2 \le D_\infty^2$, $v_{t-1,i}^{1/2} \le G_\infty$, and $\beta_{1,t} = \beta_1 \lambda^{t-1}$ gives:
18. $S_3 \le \frac{d D_\infty^2 G_\infty \beta_1}{2\alpha(1-\beta_1)} \sum_{t=2}^T \sqrt{t}\,\lambda^{t-1} \le \frac{d D_\infty^2 G_\infty \beta_1}{2\alpha(1-\beta_1)(1-\lambda)^2} = O(1)$.
19. Finally, rewrite $S_1$ by shifting the index of the second bracketed term:
20. $S_1 = \frac{1}{2(1-\beta_1)} \sum_{i=1}^d \left[ \frac{v_{1,i}^{1/2}}{\alpha_1}(x_{1,i} - x^*_i)^2 - \frac{v_{T,i}^{1/2}}{\alpha_T}(x_{T+1,i} - x^*_i)^2 + \sum_{t=2}^T (x_{t,i} - x^*_i)^2 \left(\frac{v_{t,i}^{1/2}}{\alpha_t} - \frac{v_{t-1,i}^{1/2}}{\alpha_{t-1}}\right) \right]$.
21. Dropping the nonpositive boundary term $-\frac{v_{T,i}^{1/2}}{\alpha_T}(x_{T+1,i} - x^*_i)^2 \le 0$ and applying $(x_{t,i} - x^*_i)^2 \le D_\infty^2$ to every remaining term gives:
22. $S_1 \le \frac{D_\infty^2}{2(1-\beta_1)} \sum_{i=1}^d \left[ \frac{v_{1,i}^{1/2}}{\alpha_1} + \sum_{t=2}^T \left(\frac{v_{t,i}^{1/2}}{\alpha_t} - \frac{v_{t-1,i}^{1/2}}{\alpha_{t-1}}\right) \right]$.
23. The inner sum telescopes identically to $\frac{v_{T,i}^{1/2}}{\alpha_T}$.
24. Since $v_{T,i}^{1/2} \le G_\infty$ and $\alpha_T = \alpha / \sqrt{T}$, we obtain $S_1 \le \frac{d D_\infty^2 G_\infty}{2\alpha(1-\beta_1)} \sqrt{T} = O(\sqrt{T})$.
25. Summing the bounds on $S_1$, $S_2$, and $S_3$ gives $R(T) = O(\sqrt{T})$.
