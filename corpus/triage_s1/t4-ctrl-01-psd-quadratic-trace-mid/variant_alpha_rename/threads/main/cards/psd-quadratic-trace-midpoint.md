+++
title = "Joint convexity of the Euclidean matrix-square-root trace functional on PSD pairs"
kind = "claim"

[[checks]]
id = "check-psd-quad-trace-mid"
kind = "falsification"
path = "checks/check-psd-quad-trace-mid.py"
+++

## Statement

For every integer $d \ge 1$ and all $d \times d$ complex self-adjoint positive semidefinite matrices $P_1, P_2, Q_1, Q_2 \in \mathbb{C}^{d \times d}$ (meaning $M^* = M$ and $v^* M v \ge 0$ for all $v \in \mathbb{C}^d$), letting $Y^{1/2}$ denote the unique positive semidefinite square root of a positive semidefinite matrix $Y$,
$$\operatorname{tr}\!\left(\left(\left(\frac{P_1 + P_2}{2}\right)^2 + \left(\frac{Q_1 + Q_2}{2}\right)^2\right)^{1/2}\right) \le \frac{1}{2}\operatorname{tr}\!\left((P_1^2 + Q_1^2)^{1/2}\right) + \frac{1}{2}\operatorname{tr}\!\left((P_2^2 + Q_2^2)^{1/2}\right).$$

## Proof
