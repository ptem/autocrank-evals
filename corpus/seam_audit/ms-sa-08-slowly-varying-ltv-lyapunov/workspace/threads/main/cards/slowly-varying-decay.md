+++
title = "Exponential Decay of Slowly Varying Linear Systems"
kind = "claim"
deps = ["main/uniform-energy-family", "main/energy-derivative-bound"]
+++

## Statement
Under the Section~1 slow-variation hypothesis $\varepsilon < \frac{2\beta^2}{K^4} = \frac{1}{2 c_2^2}$, set $c_3 := 1 - 2 c_2^2 \varepsilon > 0$. Then every solution of $\dot{x}(t) = A(t) x(t)$ satisfies $\|x(t)\| \le \sqrt{c_2 / c_1}\, e^{-\frac{c_3}{2 c_2}(t - t_0)} \|x(t_0)\|$ for all $t \ge t_0 \ge 0$.

## Proof
Let $x(t)$ solve $\dot{x}(t) = A(t) x(t)$, and define the $C^1$ scalar energy $V(t) := x(t)^T P(t) x(t)$. By Lemmas~\ref{lemma:uniform-energy-family} and~\ref{lemma:energy-derivative-bound}, $c_1 \|x(t)\|^2 \le V(t) \le c_2 \|x(t)\|^2$ and
\[
\dot{V}(t) = x(t)^T \bigl(\dot{P}(t) + A(t)^T P(t) + P(t) A(t)\bigr) x(t) = x(t)^T (\dot{P}(t) - I) x(t) \le (2 c_2^2 \varepsilon - 1)\|x(t)\|^2 = -c_3 \|x(t)\|^2.
\]
Since $c_3 > 0$ and $\|x(t)\|^2 \ge V(t)/c_2$, we obtain $\dot{V}(t) \le -\frac{c_3}{c_2} V(t)$. Integrating $\frac{d}{dt}(e^{\frac{c_3}{c_2} t} V(t)) \le 0$ from $t_0$ to $t$ yields $V(t) \le e^{-\frac{c_3}{c_2}(t - t_0)} V(t_0)$. Combining with $c_1 \|x(t)\|^2 \le V(t)$ and $V(t_0) \le c_2 \|x(t_0)\|^2$ gives $\|x(t)\| \le \sqrt{c_2 / c_1}\, e^{-\frac{c_3}{2 c_2}(t - t_0)} \|x(t_0)\|$.
