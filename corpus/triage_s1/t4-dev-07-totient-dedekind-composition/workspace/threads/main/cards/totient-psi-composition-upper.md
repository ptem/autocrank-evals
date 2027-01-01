+++
title = "Composition of Euler totient and multiplicative prime-plus-one product"
kind = "claim"
deps = ["multiplicative-prime-product-def"]

[[checks]]
id = "check-totient-psi-bound"
kind = "falsification"
path = "checks/check-totient-psi-bound.py"
+++

## Statement

Using the multiplicative functions $\varphi$ and $\psi$ from `multiplicative-prime-product-def`, note that for every prime $p$, $\psi(p) = p + 1$ is even when $p$ is odd, so applying $\varphi$ typically shrinks $\psi(n)$ back below $n$. Then for every integer $n \ge 1$,
$$\varphi(\psi(n)) \le n.$$

## Proof
