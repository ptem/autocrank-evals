+++
title = "Integrability of Stopped Drift Process"
kind = "claim"
deps = []
+++

## Statement
Under the negative-drift condition $(PV)(y) \le V(y) - \varepsilon$ for $y \notin F$ with $V \ge 0$, for every initial state $x \notin F$ the stopped process $Z_n := V(X_{n \wedge \tau_F}) + \varepsilon (n \wedge \tau_F)$ satisfies $\mathbb{E}_x[Z_n] < \infty$ and $\mathbb{E}_x[Z_{n+1} \mid \mathcal{F}_n] \le Z_n$ for all $n \ge 0$.

## Proof
Induct on $n$: on $\{\tau_F > n\}$, $X_n \notin F$ so $\mathbb{E}_x[V(X_{n+1}) \mid \mathcal{F}_n] = (PV)(X_n) \le V(X_n) - \varepsilon$, while on $\{\tau_F \le n\}$ both $Z_{n+1}$ and $Z_n$ coincide.
