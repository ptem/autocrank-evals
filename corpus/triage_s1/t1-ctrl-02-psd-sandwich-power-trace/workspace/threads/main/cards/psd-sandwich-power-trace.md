+++
title = "Trace inequality for powered positive semidefinite sandwiches"
kind = "claim"

[[checks]]
id = "check-psd-sandwich-trace"
kind = "falsification"
path = "checks/check-psd-sandwich-trace.py"
+++

## Statement

For every integer $n \ge 1$, all positive semidefinite Hermitian matrices $A, B \in \mathbb{C}^{n \times n}$, and all real numbers $q \ge 1$ and $r > 0$,
$$\operatorname{tr}\!\left((B A B)^{q r}\right) \le \operatorname{tr}\!\left((B^q A^q B^q)^r\right),$$
where for any positive semidefinite Hermitian matrix $H$ with spectral decomposition $H = \sum_{i=1}^n \lambda_i u_i u_i^*$ ($\lambda_i \ge 0$) and any real $p > 0$, we define $H^p := \sum_{i=1}^n \lambda_i^p u_i u_i^*$ (with $0^p = 0$).

## Proof
