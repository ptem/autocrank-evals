+++
title = "Critical fractional-power preservation of PSD order under symmetric conjugation"
kind = "claim"

[[checks]]
id = "check-psd-sandwich-power"
kind = "falsification"
path = "checks/check-psd-sandwich-power.py"
+++

## Statement

For any integer $n \ge 1$, any $n \times n$ complex self-adjoint positive semidefinite matrix $M = U \operatorname{diag}(\lambda_1, \dots, \lambda_n) U^*$ (with unitary $U$ and $\lambda_j \ge 0$), and any real $t > 0$, define $M^t := U \operatorname{diag}(\lambda_1^t, \dots, \lambda_n^t) U^*$ (with $0^t := 0$). Write $X \succeq Y$ when $X - Y$ is positive semidefinite. Then for every integer $n \ge 1$, all $n \times n$ complex self-adjoint positive semidefinite matrices $A, B \in \mathbb{C}^{n \times n}$ satisfying $A \succeq B$, and all real numbers $p \ge 1$ and $r > 0$,
$$\left(B^r A^p B^r\right)^{\frac{1 + 2r}{p + 2r}} \succeq B^{1 + 2r}.$$

## Proof
