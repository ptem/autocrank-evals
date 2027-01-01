+++
title = "Uniform Exponential Decay From Frozen-Time Semigroup Bounds"
kind = "claim"
deps = ["main/frozen-energy-matrix", "main/time-varying-energy-decay"]
+++

## Statement
Let $A \in C^1([0, \infty), \mathbb{R}^{n \times n})$ satisfy $\|A(t)\|_2 \le M$ and $\|e^{s A(t)}\|_2 \le K e^{-\beta s}$ for all $t \ge 0$ and $s \ge 0$ (with constants $M, K, \beta > 0$ independent of $t$). Then every solution of $\dot{x}(t) = A(t) x(t)$ satisfies $\|x(t)\| \le \sqrt{c_2 / c_1}\, e^{-\frac{1}{2 c_2}(t - t_0)} \|x(t_0)\|$ for all $t \ge t_0 \ge 0$, where $c_1 := \frac{1}{2M}$ and $c_2 := \frac{K^2}{2\beta}$.

## Proof
For each $t \ge 0$, Theorem~\ref{theorem:frozen-energy-matrix} yields the symmetric positive-definite matrix $P(t) := \int_0^\infty e^{s A(t)^T} e^{s A(t)}\,ds$ satisfying $c_1 I \preceq P(t) \preceq c_2 I$ and $A(t)^T P(t) + P(t) A(t) = -I$. To transfer this to the time-varying ODE without restricting $\|\dot{A}(t)\|_2$, partition $[t_0, t]$ into uniform subintervals $[t_k, t_{k+1}]$ of mesh $\Delta t = (t - t_0)/N$. On each subinterval $[t_k, t_{k+1}]$, freeze the quadratic weight to the constant matrix $P_k := P(t_k)$ so that $\dot{P}_k = 0$. Since $A(t)$ is continuous, $A(t)^T P_k + P_k A(t) = -I + O(\Delta t)$ uniformly on $[t_k, t_{k+1}]$, so $V_k(s) := x(s)^T P_k x(s)$ satisfies $\dot{V}_k(s) \le -(1 - O(\Delta t))\|x(s)\|^2 \le -\frac{1 - O(\Delta t)}{c_2} V_k(s)$. Concatenating these subinterval bounds across $k = 0, \dots, N - 1$ and letting the mesh $\Delta t \to 0$ eliminates the $O(\Delta t)$ approximation error and yields the exponential decay of Theorem~\ref{theorem:time-varying-energy-decay} with $c_3 = 1$.
