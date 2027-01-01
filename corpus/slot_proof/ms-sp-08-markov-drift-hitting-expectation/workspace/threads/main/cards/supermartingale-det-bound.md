+++
title = "Deterministic-Time Supermartingale Expectation Bound"
kind = "claim"
deps = []
+++

## Statement
If $(Z_n)_{n \ge 0}$ is an adapted sequence of integrable random variables on a filtered probability space with $\mathbb{E}[Z_{n+1} \mid \mathcal{F}_n] \le Z_n$ almost surely for all $n \ge 0$, then $\mathbb{E}[Z_m] \le \mathbb{E}[Z_0]$ for every deterministic integer $m \ge 0$.

## Proof
Take expectations of $\mathbb{E}[Z_{k+1} \mid \mathcal{F}_k] \le Z_k$ and induct on $k = 0, \dots, m - 1$.
