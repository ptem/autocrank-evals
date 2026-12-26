+++
title = "Quadratic cumulant bound for bounded random variables"
kind = "claim"
+++

## Statement

Let $X$ be a real-valued random variable on a probability space $(\Omega, \mathcal{F}, \mathbb{P})$ satisfying $a \le X \le b$ almost surely for real constants $a \le b$.
Then for every $t \in \mathbb{R}$, $\mathbb{E}[e^{t(X - \mathbb{E}[X])}] \le \exp\!\left(\frac{t^2 (b - a)^2}{8}\right)$.

## Proof

1. Set $Y := X - \mathbb{E}[X]$, $c := a - \mathbb{E}[X] \le 0$, and $d := b - \mathbb{E}[X] \ge 0$, so $\mathbb{E}[Y] = 0$, $c \le Y \le d$ a.s., and $d - c = b - a$.
2. Set $R := \max(|c|, |d|) \le b - a$. For every $t \in \mathbb{R}$, $e^{-|t|R} \le e^{tY} \le e^{|t|R}$ a.s., so $M(t) := \mathbb{E}[e^{tY}] \in (0, \infty)$.
3. On any bounded interval $(-T, T)$, the Mean Value Theorem gives $|(e^{(t+h)Y} - e^{tY})/h| \le R e^{TR}$ and $|(Y e^{(t+h)Y} - Y e^{tY})/h| \le R^2 e^{TR}$ a.s. for $t, t+h \in [-T, T]$; Dominated Convergence yields $M \in C^2(\mathbb{R})$ with $M'(t) = \mathbb{E}[Y e^{tY}]$ and $M''(t) = \mathbb{E}[Y^2 e^{tY}]$.
4. Set $\psi(t) := \ln M(t) \in C^2(\mathbb{R})$. Then $\psi(0) = 0$, $\psi'(0) = \mathbb{E}[Y] = 0$, and $\psi''(t) = \frac{\mathbb{E}[Y^2 e^{tY}]}{M(t)} - \left(\frac{\mathbb{E}[Y e^{tY}]}{M(t)}\right)^2$.
5. Under the tilted probability measure $\mathbb{Q}_t(A) := \mathbb{E}[\mathbf{1}_A e^{tY}]/M(t) \ll \mathbb{P}$, we have $c \le Y \le d$ $\mathbb{Q}_t$-a.s. and $\psi''(t) = \operatorname{Var}_{\mathbb{Q}_t}(Y)$.
6. With midpoint $m := (c + d)/2$, $|Y - m| \le (d - c)/2 = (b - a)/2$ $\mathbb{Q}_t$-a.s., so $\psi''(t) = \operatorname{Var}_{\mathbb{Q}_t}(Y) \le \mathbb{E}_{\mathbb{Q}_t}[(Y - m)^2] \le (b - a)^2 / 4$.
7. By Taylor's theorem at $0$, for every $t \in \mathbb{R}$ there exists $\xi$ between $0$ and $t$ with $\psi(t) = \frac{1}{2}\psi''(\xi) t^2 \le \frac{t^2(b - a)^2}{8}$; exponentiating finishes the proof.
