+++
title = "Almost Sure and $L^1$ Closure of Regular Martingales"
kind = "claim"
deps = ["main/def-regular-martingale"]
+++

## Statement
Every regular martingale $(X_n)_{n \ge 0}$ converges almost surely and in $L^1$ to an integrable random variable $X_\infty$,
and satisfies $X_n = \mathbb{E}[X_\infty \mid \mathcal{F}_n]$ almost surely for every $n \ge 0$.

## Proof
Uniform integrability implies $\sup_n \mathbb{E}[|X_n|] < \infty$, giving a.s. convergence $X_n \to X_\infty \in L^1$, and uniform integrability upgrades a.s. convergence to $L^1$ convergence, yielding $X_n = \mathbb{E}[X_\infty \mid \mathcal{F}_n]$.
