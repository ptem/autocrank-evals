+++
title = "Finite Expected Return Time From Potential Decrease"
kind = "claim"
deps = ["main/supermartingale-det-bound", "main/stopped-potential-integrable", "main/one-step-return-decomp"]
+++

## Statement
Let $(X_n)_{n \ge 0}$ be a time-homogeneous Markov chain on a countable state space $S$ with transition kernel $P$, let $F \subset S$ be a nonempty subset, and let $V : S \to [0, \infty)$ and $\varepsilon > 0$ satisfy $(PV)(y) \le V(y) - \varepsilon$ for all $y \notin F$ and $(PV)(x) < \infty$ for all $x \in F$, where $(PV)(z) := \sum_{w \in S} P(z, w) V(w)$. Then $\mathbb{E}_x[\tau_F^+] < \infty$ for every $x \in S$.

## Proof
For $x \notin F$, $\tau_F^+ = \tau_F$ and $Z_n = V(X_{n \wedge \tau_F}) + \varepsilon (n \wedge \tau_F)$ is an integrable nonnegative supermartingale, so $\varepsilon \mathbb{E}_x[m \wedge \tau_F] \le \mathbb{E}_x[Z_m] \le V(x)$; monotone convergence yields $\mathbb{E}_x[\tau_F^+] \le V(x)/\varepsilon$. For $x \in F$, one-step conditioning yields $\mathbb{E}_x[\tau_F^+] \le 1 + (PV)(x)/\varepsilon < \infty$.
