+++
title = "Nonnegative continuous local martingales are supermartingales with a.s. limits"
kind = "claim"
deps = ["def-stochastic-exponential"]
+++

## Statement

Every nonnegative continuous local martingale $Z = (Z_t)_{t \ge 0}$ with $Z_0 = 1$ is a supermartingale satisfying $\mathbb{E}[Z_\tau] \le 1$ for every stopping time $\tau$ (finite or infinite), and $Z_\infty := \lim_{t \to \infty} Z_t$ exists a.s. with $\mathbb{E}[Z_\infty] \le 1$.
