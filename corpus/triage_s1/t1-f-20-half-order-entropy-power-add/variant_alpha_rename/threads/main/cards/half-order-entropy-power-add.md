+++
title = "Superadditivity of order-one-half entropy power for independent sums"
kind = "claim"

[[checks]]
id = "check-half-order-epi"
kind = "falsification"
path = "checks/check-half-order-epi.py"
+++

## Statement

For a real-valued random variable $U$ admitting a probability density $p_U : \mathbb{R} \to [0, \infty)$, define
$$\Phi(U) := \left(\int_{-\infty}^{\infty} \sqrt{p_U(t)}\,dt\right)^4.$$
Then for any two independent real-valued random variables $U$ and $V$ with densities on $\mathbb{R}$ and finite $\Phi(U), \Phi(V)$,
$$\Phi(U + V) \ge \Phi(U) + \Phi(V).$$

## Proof
