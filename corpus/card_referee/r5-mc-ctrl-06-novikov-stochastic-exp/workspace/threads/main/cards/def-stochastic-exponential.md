+++
title = "Continuous local martingale, quadratic variation, and stochastic exponential"
kind = "definition"
conventions = ["stoch_exp"]
+++

## Statement

On a filtered probability space $(\Omega, \mathcal{F}, (\mathcal{F}_t)_{t \ge 0}, \mathbb{P})$ satisfying the usual conditions, for a continuous local martingale $M$ with $M_0 = 0$ and quadratic variation $\langle M \rangle$, the stochastic exponential $\mathcal{E}(M)_t = \exp(M_t - \frac{1}{2} \langle M \rangle_t)$ (`stoch_exp`) is a strictly positive continuous local martingale with $\mathcal{E}(M)_0 = 1$.
