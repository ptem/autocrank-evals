+++
title = "Sub-Gaussian exponential tail bounds for sums of independent bounded random variables"
kind = "claim"
deps = ["bounded-variable-mgf-quadratic-bound"]
+++

## Statement

Let $X_1, \dots, X_n$ ($n \ge 1$) be independent real-valued random variables satisfying $a_i \le X_i \le b_i$ almost surely with real constants $a_i \le b_i$.
Set $S_n := \sum_{i=1}^n X_i$ and $V := \sum_{i=1}^n (b_i - a_i)^2$, and assume $V > 0$.
Then for every real $\varepsilon \ge 0$, $\mathbb{P}(S_n - \mathbb{E}[S_n] \ge \varepsilon) \le \exp\!\left(-\frac{2\varepsilon^2}{V}\right)$ and $\mathbb{P}(|S_n - \mathbb{E}[S_n]| \ge \varepsilon) \le 2\exp\!\left(-\frac{2\varepsilon^2}{V}\right)$.

## Proof

1. Set $Z_i := X_i - \mathbb{E}[X_i]$, so $S_n - \mathbb{E}[S_n] = \sum_{i=1}^n Z_i$.
2. For any real $t \ge 0$, note the pointwise inequality $\mathbf{1}_{\{S_n - \mathbb{E}[S_n] \ge \varepsilon\}} \le \exp\bigl(t(S_n - \mathbb{E}[S_n] - \varepsilon)\bigr)$: on the event $\{S_n - \mathbb{E}[S_n] \ge \varepsilon\}$ the exponent is nonnegative so the right-hand side is at least $1$, while on the complement the left-hand side is $0$ and the right-hand side is positive.
3. Taking expectations and using independence of the bounded random variables $e^{t Z_1}, \dots, e^{t Z_n}$ yields $\mathbb{P}(S_n - \mathbb{E}[S_n] \ge \varepsilon) \le e^{-t\varepsilon} \mathbb{E}\!\left[\prod_{i=1}^n e^{t Z_i}\right] = e^{-t\varepsilon} \prod_{i=1}^n \mathbb{E}[e^{t Z_i}]$.
4. Applying `bounded-variable-mgf-quadratic-bound` to each $X_i$ gives $\mathbb{P}(S_n - \mathbb{E}[S_n] \ge \varepsilon) \le e^{-t\varepsilon} \prod_{i=1}^n \exp\!\left(\frac{t^2 (b_i - a_i)^2}{8}\right) = \exp\!\left(-t\varepsilon + \frac{t^2 V}{8}\right)$.
5. Because $\varepsilon \ge 0$ and $V > 0$, choose $t := \frac{4\varepsilon}{V} \ge 0$.
6. Substituting this choice of $t$ yields $-t\varepsilon + \frac{t^2 V}{8} = -\frac{4\varepsilon^2}{V} + \frac{16\varepsilon^2 V}{8 V^2} = -\frac{2\varepsilon^2}{V}$, establishing $\mathbb{P}(S_n - \mathbb{E}[S_n] \ge \varepsilon) \le \exp(-2\varepsilon^2 / V)$.
7. Applying this upper-tail bound to the independent random variables $-X_1, \dots, -X_n$, which satisfy $-b_i \le -X_i \le -a_i$ almost surely with identical interval widths $(-a_i) - (-b_i) = b_i - a_i$ and the same $V > 0$, gives $\mathbb{P}(S_n - \mathbb{E}[S_n] \le -\varepsilon) \le \exp(-2\varepsilon^2 / V)$.
8. By subadditivity of $\mathbb{P}$, $\mathbb{P}(|S_n - \mathbb{E}[S_n]| \ge \varepsilon) \le \mathbb{P}(S_n - \mathbb{E}[S_n] \ge \varepsilon) + \mathbb{P}(S_n - \mathbb{E}[S_n] \le -\varepsilon) \le 2\exp(-2\varepsilon^2 / V)$.
