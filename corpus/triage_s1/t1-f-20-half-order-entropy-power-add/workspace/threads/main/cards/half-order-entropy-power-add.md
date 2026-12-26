+++
title = "Superadditivity of order-one-half entropy power for independent sums"
kind = "claim"

[[checks]]
id = "check-half-order-epi"
kind = "falsification"
path = "checks/check-half-order-epi.py"
+++

## Statement

For a real-valued random variable $X$ admitting a probability density $f_X : \mathbb{R} \to [0, \infty)$, define its order-$1/2$ entropy power by
$$N_{1/2}(X) := \left(\int_{-\infty}^{\infty} f_X(x)^{1/2}\,dx\right)^4.$$
Then for any two independent real-valued random variables $X$ and $Y$ with densities on $\mathbb{R}$ and finite $N_{1/2}(X), N_{1/2}(Y)$,
$$N_{1/2}(X + Y) \ge N_{1/2}(X) + N_{1/2}(Y).$$

## Proof
